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
#[allow(dead_code)]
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
/// cached once per process so the UI thread never repeats JNI calls.
pub fn app_config_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        use std::sync::OnceLock;
        static FILES_DIR: OnceLock<PathBuf> = OnceLock::new();
        FILES_DIR
            .get_or_init(|| {
                if let Some(dir) = android_files_dir() {
                    return dir;
                }
                let pkg = PathBuf::from("/data/user/0/org.phireox.meteon/files");
                let _ = std::fs::create_dir_all(&pkg);
                pkg
            })
            .clone()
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
/// Cached for 2 seconds so frame renders never spam JNI or overflow local references.
pub fn system_is_dark() -> bool {
    #[cfg(target_os = "android")]
    {
        use std::sync::{Mutex, OnceLock};
        use std::time::{Duration, Instant};
        static CACHE: OnceLock<Mutex<(Instant, bool)>> = OnceLock::new();
        let lock = CACHE.get_or_init(|| {
            let val = android_is_night_mode().unwrap_or(false);
            Mutex::new((Instant::now(), val))
        });
        if let Ok(mut guard) = lock.lock() {
            if guard.0.elapsed() >= Duration::from_secs(2) {
                if let Some(val) = android_is_night_mode() {
                    guard.1 = val;
                }
                guard.0 = Instant::now();
            }
            return guard.1;
        }
    }
    false
}

/// Query the Android user's configured font scale (`Configuration.fontScale`) via JNI.
/// Cached for 2 seconds to avoid per-frame JNI overhead and local reference growth.
#[allow(dead_code)]
pub fn system_font_scale() -> f32 {
    #[cfg(target_os = "android")]
    {
        use std::sync::{Mutex, OnceLock};
        use std::time::{Duration, Instant};
        static CACHE: OnceLock<Mutex<(Instant, f32)>> = OnceLock::new();
        let lock = CACHE.get_or_init(|| {
            let val = android_font_scale().unwrap_or(1.0).clamp(0.85, 2.0);
            Mutex::new((Instant::now(), val))
        });
        if let Ok(mut guard) = lock.lock() {
            if guard.0.elapsed() >= Duration::from_secs(2) {
                if let Some(val) = android_font_scale() {
                    guard.1 = val.clamp(0.85, 2.0);
                }
                guard.0 = Instant::now();
            }
            return guard.1;
        }
    }
    1.0
}

#[cfg(target_os = "android")]
fn with_android_env<T>(
    f: impl FnOnce(&mut jni::JNIEnv<'_>, &jni::objects::JObject<'_>) -> jni::errors::Result<T>,
) -> Option<T> {
    let ctx = ndk_context::android_context();
    let vm_ptr = ctx.vm();
    let obj_ptr = ctx.context();
    if vm_ptr.is_null() || obj_ptr.is_null() {
        return None;
    }
    // SAFETY: ndk_context guarantees vm and context pointers live for the process lifetime.
    let vm = unsafe { jni::JavaVM::from_raw(vm_ptr.cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let res = env.with_local_frame(16, |env| {
        // Do not drop the global context reference owned by ndk_context.
        let context =
            std::mem::ManuallyDrop::new(unsafe { jni::objects::JObject::from_raw(obj_ptr.cast()) });
        f(env, &context)
    });
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
        log::warn!("Cleared pending JNI exception during platform query");
        return None;
    }
    res.ok()
}

#[cfg(target_os = "android")]
fn android_files_dir() -> Option<PathBuf> {
    let path = with_android_env(|env, context| {
        let file_obj = env
            .call_method(context, "getFilesDir", "()Ljava/io/File;", &[])?
            .l()?;
        let path_obj = env
            .call_method(&file_obj, "getAbsolutePath", "()Ljava/lang/String;", &[])?
            .l()?;
        let jstr = jni::objects::JString::from(path_obj);
        let rust_str: String = env.get_string(&jstr)?.into();
        Ok(rust_str)
    })?;
    let dir = PathBuf::from(path);
    let _ = std::fs::create_dir_all(&dir);
    Some(dir)
}

#[cfg(target_os = "android")]
fn android_is_night_mode() -> Option<bool> {
    with_android_env(|env, context| {
        let res = env
            .call_method(
                context,
                "getResources",
                "()Landroid/content/res/Resources;",
                &[],
            )?
            .l()?;
        let cfg = env
            .call_method(
                &res,
                "getConfiguration",
                "()Landroid/content/res/Configuration;",
                &[],
            )?
            .l()?;
        let ui_mode = env.get_field(&cfg, "uiMode", "I")?.i()?;
        Ok((ui_mode & 0x30) == 0x20)
    })
}

#[cfg(target_os = "android")]
fn android_font_scale() -> Option<f32> {
    with_android_env(|env, context| {
        let res = env
            .call_method(
                context,
                "getResources",
                "()Landroid/content/res/Resources;",
                &[],
            )?
            .l()?;
        let cfg = env
            .call_method(
                &res,
                "getConfiguration",
                "()Landroid/content/res/Configuration;",
                &[],
            )?
            .l()?;
        env.get_field(&cfg, "fontScale", "F")?.f()
    })
}

/// Copy plain text to the Android system clipboard via safe JNI.
/// Returns `false` on non-Android targets or when the clipboard service is unavailable.
pub fn copy_to_clipboard(text: &str) -> bool {
    #[cfg(target_os = "android")]
    {
        return with_android_env(|env, context| {
            let service_name = env.new_string("clipboard")?;
            let manager = env
                .call_method(
                    context,
                    "getSystemService",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    &[(&service_name).into()],
                )?
                .l()?;
            if manager.is_null() {
                return Ok(false);
            }
            let clip_cls = env.find_class("android/content/ClipData")?;
            let label = env.new_string("Meteon")?;
            let body = env.new_string(text)?;
            let clip = env
                .call_static_method(
                    clip_cls,
                    "newPlainText",
                    "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;",
                    &[(&label).into(), (&body).into()],
                )?
                .l()?;
            env.call_method(
                &manager,
                "setPrimaryClip",
                "(Landroid/content/ClipData;)V",
                &[(&clip).into()],
            )?;
            Ok(true)
        })
        .unwrap_or(false);
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = text;
        false
    }
}
