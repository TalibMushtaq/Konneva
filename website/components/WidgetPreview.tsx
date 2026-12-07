/**
 * Static product mock used in the hero. It mirrors the real compact widget
 * closely enough to communicate the product without shipping a screenshot.
 */
export function WidgetPreview() {
  return (
    <div className="preview" aria-label="Preview of the Konneva tray widget">
      <div className="preview-bar">
        <img src="/konneva-icon.png" alt="" width={22} height={22} />
        <span>Mon, 7 Dec</span>
        <span className="preview-status">
          <i />
          Connected
        </span>
      </div>

      <div className="preview-widget">
        <div className="preview-green">
          <div className="preview-title">
            <span className="preview-dot" />
            <strong>College Wi-Fi</strong>
            <span>Connected</span>
          </div>

          <svg viewBox="0 0 328 150" className="preview-map" role="img" aria-label="Connection path">
            <line x1="58" y1="85" x2="98" y2="85" />
            <line x1="144" y1="85" x2="194" y2="85" />
            <line x1="222" y1="85" x2="270" y2="85" />
            <g className="preview-node" transform="translate(34 85)">
              <circle r="19" />
              <g className="preview-ic">
                <rect x="-8" y="-7" width="16" height="11" rx="1.8" />
                <path d="M-11 8h22" />
              </g>
            </g>
            <g className="preview-node" transform="translate(120 85)">
              <circle r="19" />
              <g className="preview-ic">
                <path d="M-10 -2a14 14 0 0120 0M-6 2.5a8.5 8.5 0 0112 0" />
                <circle cy="7" r="1.2" />
              </g>
            </g>
            <g className="preview-plug">
              <rect x="198" y="116" width="20" height="9" rx="2" />
              <line x1="208" y1="118" x2="208" y2="62" />
              <circle cx="208" cy="118" r="3.5" />
            </g>
            <g className="preview-node" transform="translate(294 85)">
              <circle r="19" />
              <g className="preview-ic">
                <circle r="9" />
                <path d="M-9 0h18M0 -9c-6 5-6 13 0 18M0 -9c6 5 6 13 0 18" />
              </g>
            </g>
            <text x="34" y="141">This PC</text>
            <text x="120" y="141">Wi-Fi</text>
            <text x="208" y="141">Firewall</text>
            <text x="294" y="141">Internet</text>
          </svg>

          <h3>Connected</h3>
          <p>Internet is working.</p>
        </div>

        <div className="preview-ticket">
          <dl>
            <div>
              <dt>Network</dt>
              <dd>Campus Wi-Fi</dd>
            </div>
            <div>
              <dt>IP address</dt>
              <dd>192.168.150.20</dd>
            </div>
            <div>
              <dt>Gateway</dt>
              <dd>192.168.150.1</dd>
            </div>
            <div>
              <dt>Last sign-in</dt>
              <dd>09:42</dd>
            </div>
          </dl>
          <div className="preview-action">
            <span>Log in again</span>
            <b>→</b>
          </div>
          <div className="preview-tabs">
            <span>Networks</span>
            <span>Activity</span>
            <span>Settings</span>
          </div>
        </div>
      </div>
      <p className="preview-caption">Quietly in your tray. One login when you need it.</p>
    </div>
  );
}
