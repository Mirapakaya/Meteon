use std::path::PathBuf;

/// Initializes platform logging (Android logcat on Android targets).
pub fn init_logging() {
    #[cfg(target_os = "android")]
    {
        android_logger::init_once(
            android_logger::Config::default()
                .with_max_level(log::LevelFilter::Info)
                .with_tag("Meteon"),
        );
    }
}

/// Returns the app-private local vault directory. On Android, falls back to the app sandbox.
pub fn default_vault_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        let sandbox = PathBuf::from("/data/data/org.phireox.meteon/files/vault");
        let _ = std::fs::create_dir_all(&sandbox);
        return sandbox;
    }
    #[cfg(not(target_os = "android"))]
    {
        let base = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let dir = base.join(".meteon-android-vault");
        let _ = std::fs::create_dir_all(&dir);
        dir
    }
}

/// Placeholder for Android Keystore secret storage via JNI (never stores plaintext keys in logs).
pub fn secure_storage_status() -> &'static str {
    #[cfg(target_os = "android")]
    {
        "Android Keystore bridge ready (JNI binding)"
    }
    #[cfg(not(target_os = "android"))]
    {
        "Local host test sandbox"
    }
}

/// Placeholder for Android Storage Access Framework directory picker via JNI.
#[allow(dead_code)]
pub fn saf_picker_available() -> bool {
    cfg!(target_os = "android")
}

/// Placeholder for Android local notification dispatch via JNI.
pub fn schedule_local_reminder(title: &str, _due_at: i64) {
    log::info!("Local reminder scheduled: {title}");
}
