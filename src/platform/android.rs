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

use std::path::PathBuf;

/// Honest runtime capability report for Android platform integrations.
/// Nothing reports `true` until a real JNI/OS binding is implemented and wired.
#[derive(Debug, Clone, Copy)]
pub struct PlatformCapabilities {
    pub app_files_dir: bool,
    pub saf_picker: bool,
    pub photo_picker: bool,
    pub keystore: bool,
    pub alarm_notifications: bool,
    pub share_intent: bool,
    pub talkback_accesskit: bool,
}

pub fn capabilities() -> PlatformCapabilities {
    PlatformCapabilities {
        app_files_dir: true,
        saf_picker: false,          // JNI ActivityResultLauncher not yet wired
        photo_picker: false,        // JNI PhotoPicker not yet wired
        keystore: false,            // JNI AndroidKeyStore not yet wired
        alarm_notifications: false, // JNI AlarmManager + NotificationChannel not yet wired
        share_intent: false,        // JNI Intent.ACTION_SEND receiver not yet wired
        talkback_accesskit: false,  // Tessera Android AccessKit adapter not yet connected upstream
    }
}

/// Resolve the app-private directory for Meteon vaults.
/// On Android, uses the Activity's `getFilesDir()` via `ndk-context` + `jni` when available,
/// falling back to the package-scoped app files path. Never uses a hardcoded fake host path on device.
pub fn app_config_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        if let Some(dir) = android_files_dir() {
            return dir;
        }
        let pkg = PathBuf::from("/data/user/0/org.phireox.meteon/files");
        let _ = std::fs::create_dir_all(&pkg);
        pkg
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

pub fn default_vault_dir() -> PathBuf {
    let dir = app_config_dir().join("vault");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Candidate legacy Meteon 3.0.0 directories for non-destructive migration discovery.
pub fn legacy_vault_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let base = app_config_dir();
    out.push(base.clone());
    if let Some(parent) = base.parent() {
        out.push(parent.join("app_data"));
        out.push(parent.join("vaults"));
    }
    out
}

#[cfg(target_os = "android")]
fn android_files_dir() -> Option<PathBuf> {
    let ctx = ndk_context::android_context();
    let vm_ptr = ctx.vm();
    let obj_ptr = ctx.context();
    if vm_ptr.is_null() || obj_ptr.is_null() {
        return None;
    }
    // SAFETY: ndk_context guarantees vm and context pointers remain valid for the process lifetime.
    let vm = unsafe { jni::JavaVM::from_raw(vm_ptr.cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let context = unsafe { jni::objects::JObject::from_raw(obj_ptr.cast()) };
    let file_obj = env
        .call_method(&context, "getFilesDir", "()Ljava/io/File;", &[])
        .ok()?
        .l()
        .ok()?;
    let path_obj = env
        .call_method(&file_obj, "getAbsolutePath", "()Ljava/lang/String;", &[])
        .ok()?
        .l()
        .ok()?;
    let jstr = jni::objects::JString::from(path_obj);
    let rust_str: String = env.get_string(&jstr).ok()?.into();
    // Do not drop the global context reference owned by ndk_context.
    std::mem::forget(context);
    let dir = PathBuf::from(rust_str);
    let _ = std::fs::create_dir_all(&dir);
    Some(dir)
}

/// Honest status string for Settings -> Privacy & security.
pub fn secure_storage_status() -> &'static str {
    let caps = capabilities();
    if caps.keystore {
        "Android Keystore active"
    } else if cfg!(target_os = "android") {
        "App-private storage (Android Keystore JNI binding pending)"
    } else {
        "Local host sandbox (Keystore not applicable)"
    }
}

/// Honestly reports whether OS-level scheduled notifications are active yet.
pub fn schedule_local_reminder(title: &str, due_at: i64) -> bool {
    let caps = capabilities();
    if caps.alarm_notifications {
        log::info!("Scheduling native reminder at {due_at}: {title}");
        true
    } else {
        log::info!("Stored local in-app reminder for {due_at} (AlarmManager JNI pending)");
        false
    }
}

/// Query the Android system night mode (`UI_MODE_NIGHT_MASK & UI_MODE_NIGHT_YES`) via JNI.
/// Falls back to `true` on host test runs where no Android Context exists.
pub fn system_is_dark() -> bool {
    #[cfg(target_os = "android")]
    {
        if let Some(dark) = android_is_night_mode() {
            return dark;
        }
    }
    true
}

/// Query the Android user's configured font scale (`Configuration.fontScale`) via JNI.
#[allow(dead_code)]
pub fn system_font_scale() -> f32 {
    #[cfg(target_os = "android")]
    {
        if let Some(scale) = android_font_scale() {
            return scale.clamp(0.85, 2.0);
        }
    }
    1.0
}

#[cfg(target_os = "android")]
fn android_is_night_mode() -> Option<bool> {
    let ctx = ndk_context::android_context();
    let vm_ptr = ctx.vm();
    let obj_ptr = ctx.context();
    if vm_ptr.is_null() || obj_ptr.is_null() {
        return None;
    }
    let vm = unsafe { jni::JavaVM::from_raw(vm_ptr.cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let context = unsafe { jni::objects::JObject::from_raw(obj_ptr.cast()) };
    let res = env
        .call_method(
            &context,
            "getResources",
            "()Landroid/content/res/Resources;",
            &[],
        )
        .ok()?
        .l()
        .ok()?;
    let cfg = env
        .call_method(
            &res,
            "getConfiguration",
            "()Landroid/content/res/Configuration;",
            &[],
        )
        .ok()?
        .l()
        .ok()?;
    let ui_mode = env.get_field(&cfg, "uiMode", "I").ok()?.i().ok()?;
    std::mem::forget(context);
    Some((ui_mode & 0x30) == 0x20)
}

#[cfg(target_os = "android")]
fn android_font_scale() -> Option<f32> {
    let ctx = ndk_context::android_context();
    let vm_ptr = ctx.vm();
    let obj_ptr = ctx.context();
    if vm_ptr.is_null() || obj_ptr.is_null() {
        return None;
    }
    let vm = unsafe { jni::JavaVM::from_raw(vm_ptr.cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let context = unsafe { jni::objects::JObject::from_raw(obj_ptr.cast()) };
    let res = env
        .call_method(
            &context,
            "getResources",
            "()Landroid/content/res/Resources;",
            &[],
        )
        .ok()?
        .l()
        .ok()?;
    let cfg = env
        .call_method(
            &res,
            "getConfiguration",
            "()Landroid/content/res/Configuration;",
            &[],
        )
        .ok()?
        .l()
        .ok()?;
    let scale = env.get_field(&cfg, "fontScale", "F").ok()?.f().ok()?;
    std::mem::forget(context);
    Some(scale)
}
