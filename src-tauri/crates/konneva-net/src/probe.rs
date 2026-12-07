//! Credential-free connectivity probes.
//!
//! Probes contact third-party endpoints (Google, Mozilla, Cloudflare by
//! default). They never send credentials and never follow redirects; a
//! redirect or an unexpected body is treated as a captive-portal intercept.
//! The probe client is bound to the Wi-Fi IPv4 address so it does not measure
//! the wrong interface on a multi-homed machine.

use std::net::Ipv4Addr;
use std::time::{Duration, Instant};

use konneva_types::{HttpObservation, ProbeClass, ProbeObservation, SafeMsg};
use reqwest::redirect::Policy;
use thiserror::Error;
use url::Url;

#[derive(Debug, Error)]
pub enum ProbeError {
    #[error("could not build the probe client")]
    Build,
    #[error("probe request failed")]
    Request,
    #[error("probe response was too large")]
    TooLarge,
}

/// One connectivity-check endpoint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeEndpoint {
    pub url: Url,
    /// Status that means "the real internet answered".
    pub expected_status: u16,
    /// Optional body marker that must also be present.
    pub expected_body: Option<String>,
    /// HTTPS (or otherwise trusted) success is strong evidence of internet.
    /// A plain-HTTP success can be injected by a transparent proxy/portal.
    pub strong: bool,
}

impl ProbeEndpoint {
    pub fn new(url: &str, expected_status: u16, expected_body: Option<&str>) -> Self {
        let url = Url::parse(url).expect("default probe URL is valid");
        Self {
            strong: url.scheme() == "https",
            url,
            expected_status,
            expected_body: expected_body.map(str::to_string),
        }
    }

    /// Mark an endpoint as strong even if it uses HTTP (tests only).
    pub fn with_strong(mut self, strong: bool) -> Self {
        self.strong = strong;
        self
    }

    /// Build an endpoint from the settings list, inferring the common checks.
    pub fn from_url(url: &str) -> Result<Self, url::ParseError> {
        let parsed = Url::parse(url)?;
        let (expected_status, expected_body) = if url.contains("generate_204") {
            (204, None)
        } else if url.contains("success.txt") {
            (200, Some("success".to_string()))
        } else {
            (200, None)
        };
        Ok(Self {
            strong: parsed.scheme() == "https",
            url: parsed,
            expected_status,
            expected_body,
        })
    }
}

/// Default probes: two independent operators plus a body-checked endpoint.
pub fn default_endpoints() -> Vec<ProbeEndpoint> {
    vec![
        ProbeEndpoint::new(
            "https://connectivitycheck.gstatic.com/generate_204",
            204,
            None,
        ),
        ProbeEndpoint::new(
            "http://detectportal.firefox.com/success.txt",
            200,
            Some("success"),
        ),
        ProbeEndpoint::new("https://www.cloudflare.com/cdn-cgi/trace", 200, None),
    ]
}

#[derive(Clone, Debug)]
pub struct ProbeConfig {
    pub wifi_ip: Ipv4Addr,
    pub endpoints: Vec<ProbeEndpoint>,
    /// Portal root to fetch (read-only, no credentials) when interception is seen.
    pub portal_url: Option<Url>,
    pub connect_timeout: Duration,
    pub total_timeout: Duration,
    pub max_body_bytes: usize,
}

impl ProbeConfig {
    pub fn new(wifi_ip: Ipv4Addr) -> Self {
        Self {
            wifi_ip,
            endpoints: default_endpoints(),
            portal_url: None,
            connect_timeout: Duration::from_secs(4),
            total_timeout: Duration::from_secs(8),
            max_body_bytes: 256 * 1024,
        }
    }
}

/// Probe outcome plus the portal-root observation when one was fetched.
#[derive(Clone, Debug)]
pub struct ProbeReport {
    pub class: ProbeClass,
    pub portal: Option<ProbeObservation>,
    pub detail: SafeMsg,
}

pub struct ProbeClient {
    client: reqwest::Client,
    config: ProbeConfig,
}

impl ProbeClient {
    pub fn new(config: ProbeConfig) -> Result<Self, ProbeError> {
        let client = reqwest::Client::builder()
            .redirect(Policy::none())
            .no_proxy()
            .local_address(std::net::IpAddr::V4(config.wifi_ip))
            .connect_timeout(config.connect_timeout)
            .timeout(config.total_timeout)
            .user_agent(format!("Konneva/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|_| ProbeError::Build)?;

        Ok(Self { client, config })
    }

    pub async fn probe(&self) -> ProbeReport {
        let mut saw_response = false;
        let mut weak_internet = false;

        for endpoint in &self.config.endpoints {
            match self.get(&endpoint.url).await {
                Ok(observation) => {
                    saw_response = true;
                    let class = classify(endpoint, &observation);
                    match class {
                        ProbeClass::Internet => {
                            if endpoint.strong {
                                return ProbeReport {
                                    class,
                                    portal: None,
                                    detail: SafeMsg::new(
                                        "an independent HTTPS endpoint answered as expected",
                                    ),
                                };
                            }
                            // A plain-HTTP success can be injected by the portal
                            // proxy. Keep looking for a strong endpoint or the
                            // portal root before declaring internet.
                            weak_internet = true;
                        }
                        ProbeClass::PortalIntercept => {
                            let portal = match &self.config.portal_url {
                                Some(url) => self.portal_observation(url).await,
                                None => Some(to_probe_observation(endpoint, &observation)),
                            };
                            return ProbeReport {
                                class,
                                portal,
                                detail: SafeMsg::new(
                                    "a probe was redirected or returned an unexpected body",
                                ),
                            };
                        }
                        ProbeClass::NoInternet | ProbeClass::Unknown => {}
                    }
                }
                Err(_) => continue,
            }
        }

        // No strong endpoint succeeded. A captive portal can block TLS and
        // answer only on its gateway root, so try that read-only page before
        // declaring "no internet". The supervisor still runs provider
        // detection on it.
        if let Some(url) = &self.config.portal_url
            && let Some(portal) = self.portal_observation(url).await
        {
            return ProbeReport {
                class: ProbeClass::PortalIntercept,
                portal: Some(portal),
                detail: SafeMsg::new("probes failed but the portal root answered"),
            };
        }

        ProbeReport {
            class: if saw_response || weak_internet {
                ProbeClass::Unknown
            } else {
                ProbeClass::NoInternet
            },
            portal: None,
            detail: SafeMsg::new(if saw_response || weak_internet {
                "probe endpoints answered, but none gave strong internet evidence"
            } else {
                "no probe endpoint could be reached"
            }),
        }
    }

    /// Read-only portal-root fetch used by provider detection. Never carries
    /// credentials and never follows redirects.
    pub async fn portal_observation(&self, url: &Url) -> Option<ProbeObservation> {
        let started = Instant::now();
        let response = self.client.get(url.clone()).send().await.ok()?;
        let status = response.status().as_u16();
        let headers = response.headers().clone();
        let body = self.read_body(response).await.ok()?;

        Some(ProbeObservation {
            requested_url: url.clone(),
            final_url: url.clone(),
            status,
            headers,
            body_excerpt: body,
            elapsed_ms: started.elapsed().as_millis() as u64,
        })
    }

    async fn get(&self, url: &Url) -> Result<HttpObservation, ProbeError> {
        let started = Instant::now();
        let response = self
            .client
            .get(url.clone())
            .send()
            .await
            .map_err(|_| ProbeError::Request)?;
        let status = response.status().as_u16();
        let headers = response.headers().clone();
        let body = self.read_body(response).await?;

        Ok(HttpObservation {
            final_url: url.clone(),
            status,
            headers,
            body,
            elapsed_ms: started.elapsed().as_millis() as u64,
        })
    }

    async fn read_body(&self, mut response: reqwest::Response) -> Result<Vec<u8>, ProbeError> {
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| ProbeError::Request)? {
            if body.len().saturating_add(chunk.len()) > self.config.max_body_bytes {
                return Err(ProbeError::TooLarge);
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }
}

fn classify(endpoint: &ProbeEndpoint, observation: &HttpObservation) -> ProbeClass {
    if (300..400).contains(&observation.status) {
        return ProbeClass::PortalIntercept;
    }

    if observation.status != endpoint.expected_status {
        // A 200 page where a 204 was expected is the classic captive portal.
        return if (200..300).contains(&observation.status) {
            ProbeClass::PortalIntercept
        } else {
            ProbeClass::Unknown
        };
    }

    match &endpoint.expected_body {
        Some(expected) => {
            if observation.body_text().contains(expected) {
                ProbeClass::Internet
            } else {
                ProbeClass::PortalIntercept
            }
        }
        None => ProbeClass::Internet,
    }
}

fn to_probe_observation(
    endpoint: &ProbeEndpoint,
    observation: &HttpObservation,
) -> ProbeObservation {
    ProbeObservation {
        requested_url: endpoint.url.clone(),
        final_url: observation.final_url.clone(),
        status: observation.status,
        headers: observation.headers.clone(),
        body_excerpt: observation.body.clone(),
        elapsed_ms: observation.elapsed_ms,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn config(server: &MockServer, endpoints: Vec<ProbeEndpoint>) -> ProbeConfig {
        let mut config = ProbeConfig::new(Ipv4Addr::LOCALHOST);
        config.endpoints = endpoints;
        config.connect_timeout = Duration::from_millis(300);
        config.total_timeout = Duration::from_millis(800);
        config.max_body_bytes = 1024;
        config.portal_url =
            Some(Url::parse(&format!("{}/portal", server.uri())).expect("valid portal URL"));
        config
    }

    fn endpoint(server: &MockServer, path: &str, status: u16, body: Option<&str>) -> ProbeEndpoint {
        ProbeEndpoint::new(&format!("{}{}", server.uri(), path), status, body).with_strong(true)
    }

    #[tokio::test]
    async fn expected_204_is_internet() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/generate_204"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;

        let client = ProbeClient::new(config(
            &server,
            vec![endpoint(&server, "/generate_204", 204, None)],
        ))
        .expect("client");
        assert_eq!(client.probe().await.class, ProbeClass::Internet);
    }

    #[tokio::test]
    async fn expected_body_is_internet() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/success.txt"))
            .respond_with(ResponseTemplate::new(200).set_body_string("success"))
            .mount(&server)
            .await;

        let client = ProbeClient::new(config(
            &server,
            vec![endpoint(&server, "/success.txt", 200, Some("success"))],
        ))
        .expect("client");
        assert_eq!(client.probe().await.class, ProbeClass::Internet);
    }

    #[tokio::test]
    async fn wrong_body_is_portal_intercept() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/success.txt"))
            .respond_with(ResponseTemplate::new(200).set_body_string("<html>login</html>"))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/portal"))
            .respond_with(ResponseTemplate::new(200).set_body_string("Sophos portal"))
            .mount(&server)
            .await;

        let client = ProbeClient::new(config(
            &server,
            vec![endpoint(&server, "/success.txt", 200, Some("success"))],
        ))
        .expect("client");
        let report = client.probe().await;

        assert_eq!(report.class, ProbeClass::PortalIntercept);
        let portal = report.portal.expect("portal observation");
        assert!(portal.body_text().contains("Sophos"));
    }

    #[tokio::test]
    async fn redirect_is_not_followed() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/generate_204"))
            .respond_with(
                ResponseTemplate::new(302).insert_header("Location", "http://192.0.2.1:8090/"),
            )
            .mount(&server)
            .await;

        let mut config = config(&server, vec![endpoint(&server, "/generate_204", 204, None)]);
        config.portal_url = None;
        let client = ProbeClient::new(config).expect("client");
        let report = client.probe().await;

        assert_eq!(report.class, ProbeClass::PortalIntercept);
        assert_eq!(server.received_requests().await.expect("requests").len(), 1);
    }

    #[tokio::test]
    async fn timeout_is_no_internet() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/slow"))
            .respond_with(ResponseTemplate::new(204).set_delay(Duration::from_secs(2)))
            .mount(&server)
            .await;

        let mut config = config(&server, vec![endpoint(&server, "/slow", 204, None)]);
        config.portal_url = None;
        let client = ProbeClient::new(config).expect("client");
        assert_eq!(client.probe().await.class, ProbeClass::NoInternet);
    }

    #[tokio::test]
    async fn connection_refused_is_no_internet() {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("listener");
        let port = listener.local_addr().expect("addr").port();
        drop(listener);

        let mut config = ProbeConfig::new(Ipv4Addr::LOCALHOST);
        config.connect_timeout = Duration::from_millis(200);
        config.total_timeout = Duration::from_millis(400);
        config.endpoints = vec![ProbeEndpoint::new(
            &format!("http://127.0.0.1:{port}/generate_204"),
            204,
            None,
        )];

        let client = ProbeClient::new(config).expect("client");
        assert_eq!(client.probe().await.class, ProbeClass::NoInternet);
    }

    #[tokio::test]
    async fn tls_failure_is_no_internet() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/generate_204"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;

        let mut config = ProbeConfig::new(Ipv4Addr::LOCALHOST);
        config.connect_timeout = Duration::from_millis(200);
        config.total_timeout = Duration::from_millis(400);
        let port = Url::parse(&server.uri())
            .expect("URI")
            .port()
            .expect("port");
        config.endpoints = vec![ProbeEndpoint::new(
            &format!("https://127.0.0.1:{port}/generate_204"),
            204,
            None,
        )];

        let client = ProbeClient::new(config).expect("client");
        assert_eq!(client.probe().await.class, ProbeClass::NoInternet);
    }

    #[tokio::test]
    async fn second_endpoint_can_succeed_after_a_failure() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/generate_204"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;

        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("listener");
        let dead_port = listener.local_addr().expect("addr").port();
        drop(listener);

        let config = config(
            &server,
            vec![
                ProbeEndpoint::new(
                    &format!("http://127.0.0.1:{dead_port}/generate_204"),
                    204,
                    None,
                ),
                endpoint(&server, "/generate_204", 204, None),
            ],
        );

        let client = ProbeClient::new(config).expect("client");
        assert_eq!(client.probe().await.class, ProbeClass::Internet);
    }

    #[tokio::test]
    async fn portal_root_can_explain_failed_tls_probes() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/portal"))
            .respond_with(ResponseTemplate::new(200).set_body_string("Sophos portal"))
            .mount(&server)
            .await;

        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("listener");
        let dead_port = listener.local_addr().expect("addr").port();
        drop(listener);

        let config = config(
            &server,
            vec![ProbeEndpoint::new(
                &format!("https://127.0.0.1:{dead_port}/generate_204"),
                204,
                None,
            )],
        );
        let client = ProbeClient::new(config).expect("client");
        let report = client.probe().await;

        assert_eq!(report.class, ProbeClass::PortalIntercept);
        assert!(
            report
                .portal
                .expect("portal observation")
                .body_text()
                .contains("Sophos")
        );
    }

    #[tokio::test]
    #[cfg(target_os = "linux")]
    #[ignore = "contacts third-party probe endpoints on the current Wi-Fi"]
    async fn live_default_probe() {
        use crate::WifiMonitor;
        let monitor = crate::LinuxNmcliMonitor;
        let snapshot = monitor
            .snapshot()
            .await
            .expect("snapshot")
            .expect("active Wi-Fi");
        let wifi_ip = snapshot.ipv4.expect("Wi-Fi IPv4");

        let client = ProbeClient::new(ProbeConfig::new(wifi_ip)).expect("probe client");
        let report = client.probe().await;
        println!("class={:?} detail={}", report.class, report.detail);
        assert_eq!(report.class, ProbeClass::Internet);
    }
}
