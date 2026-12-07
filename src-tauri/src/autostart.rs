//! Minimal per-user autostart. No plugin, so `--autostart` and the
//! minimized-to-tray behaviour stay under our control.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use thiserror::Error;

pub const APP_NAME: &str = "Konneva";

#[derive(Debug, Error)]
pub enum AutostartError {
    #[error("autostart is unsupported on this platform")]
    Unsupported,
    #[error("autostart I/O failed: {0}")]
    Io(#[from] io::Error),
    #[error("autostart entry was not written correctly")]
    ReadBack,
}

#[derive(Clone, Debug)]
pub struct Autostart {
    executable: PathBuf,
    config_home: Option<PathBuf>,
}

impl Autostart {
    pub fn new(executable: impl Into<PathBuf>) -> Self {
        Self {
            executable: executable.into(),
            config_home: None,
        }
    }

    /// Test hook: point the Linux `.desktop` entry at a disposable config home.
    #[cfg(test)]
    pub fn with_config_home(
        executable: impl Into<PathBuf>,
        config_home: impl Into<PathBuf>,
    ) -> Self {
        Self {
            executable: executable.into(),
            config_home: Some(config_home.into()),
        }
    }

    fn desktop_path(&self) -> Option<PathBuf> {
        let config = self
            .config_home
            .clone()
            .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
        Some(config.join("autostart").join("konneva.desktop"))
    }

    pub fn enable(&self) -> Result<(), AutostartError> {
        platform_enable(self)
    }

    pub fn disable(&self) -> Result<(), AutostartError> {
        platform_disable(self)
    }

    pub fn is_enabled(&self) -> bool {
        platform_is_enabled(self)
    }

    pub fn hyprland_snippet(&self) -> String {
        format!("exec-once = {} --autostart", self.executable.display())
    }
}

#[cfg(target_os = "linux")]
fn desktop_contents(executable: &Path) -> String {
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name={APP_NAME}\n\
         Comment=Captive-portal auto-login for Sophos networks\n\
         Exec=\"{}\" --autostart\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n\
         Hidden=false\n",
        executable.display()
    )
}

#[cfg(target_os = "linux")]
fn platform_enable(autostart: &Autostart) -> Result<(), AutostartError> {
    let path = autostart
        .desktop_path()
        .ok_or(AutostartError::Unsupported)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, desktop_contents(&autostart.executable))?;

    let read_back = fs::read_to_string(&path)?;
    if !read_back.contains("--autostart")
        || !read_back.contains(&autostart.executable.display().to_string())
    {
        return Err(AutostartError::ReadBack);
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn platform_disable(autostart: &Autostart) -> Result<(), AutostartError> {
    let Some(path) = autostart.desktop_path() else {
        return Err(AutostartError::Unsupported);
    };
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(AutostartError::Io(error)),
    }
}

#[cfg(target_os = "linux")]
fn platform_is_enabled(autostart: &Autostart) -> bool {
    let Some(path) = autostart.desktop_path() else {
        return false;
    };
    fs::read_to_string(path)
        .map(|text| {
            text.contains("--autostart")
                && text.contains(&autostart.executable.display().to_string())
        })
        .unwrap_or(false)
}

#[cfg(target_os = "windows")]
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

#[cfg(target_os = "windows")]
fn platform_enable(autostart: &Autostart) -> Result<(), AutostartError> {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu.create_subkey(RUN_KEY)?;
    let value = format!("\"{}\" --autostart", autostart.executable.display());
    key.set_value(APP_NAME, &value)?;

    let read_back: String = key.get_value(APP_NAME)?;
    if read_back != value {
        return Err(AutostartError::ReadBack);
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn platform_disable(_autostart: &Autostart) -> Result<(), AutostartError> {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = match hkcu.open_subkey_with_flags(RUN_KEY, winreg::enums::KEY_SET_VALUE) {
        Ok(key) => key,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(AutostartError::Io(error)),
    };
    match key.delete_value(APP_NAME) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(AutostartError::Io(error)),
    }
}

#[cfg(target_os = "windows")]
fn platform_is_enabled(autostart: &Autostart) -> bool {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(key) = hkcu.open_subkey(RUN_KEY) else {
        return false;
    };
    let value: Result<String, _> = key.get_value(APP_NAME);
    value
        .map(|value| value.contains(&autostart.executable.display().to_string()))
        .unwrap_or(false)
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn platform_enable(_autostart: &Autostart) -> Result<(), AutostartError> {
    Err(AutostartError::Unsupported)
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn platform_disable(_autostart: &Autostart) -> Result<(), AutostartError> {
    Err(AutostartError::Unsupported)
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn platform_is_enabled(_autostart: &Autostart) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hyprland_snippet_contains_autostart() {
        let autostart = Autostart::new("/usr/bin/konneva");
        assert_eq!(
            autostart.hyprland_snippet(),
            "exec-once = /usr/bin/konneva --autostart"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn desktop_entry_has_exec_and_autostart() {
        let text = desktop_contents(Path::new("/usr/bin/konneva"));
        assert!(text.contains("Exec=\"/usr/bin/konneva\" --autostart"));
        assert!(text.contains("X-GNOME-Autostart-enabled=true"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn enable_reads_back_and_disable_removes() {
        let dir = std::env::temp_dir().join(format!(
            "konneva-autostart-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        let autostart = Autostart::with_config_home("/usr/bin/konneva", &dir);

        autostart.enable().expect("enable");
        assert!(autostart.is_enabled());

        let entry = dir.join("autostart/konneva.desktop");
        let text = fs::read_to_string(&entry).expect("desktop file");
        assert!(text.contains("--autostart"));

        autostart.disable().expect("disable");
        assert!(!autostart.is_enabled());
        assert!(!entry.exists());

        let _ = fs::remove_dir_all(dir);
    }
}
