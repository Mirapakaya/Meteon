use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver},
};
use std::thread;

use meteon_core::assistant::{AiProvider, ProviderConfig};

pub struct AiJobResult {
    pub provider_label: String,
    pub outcome: Result<String, String>,
}

pub struct AiWorker {
    cancel: Arc<AtomicBool>,
    rx: Receiver<AiJobResult>,
}

impl AiWorker {
    pub fn spawn(
        provider: AiProvider,
        cfg: ProviderConfig,
        system_prompt: String,
        user_prompt: String,
    ) -> Self {
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_bg = Arc::clone(&cancel);
        let (tx, rx) = mpsc::channel();
        let label = provider.label().to_string();
        thread::spawn(move || {
            let outcome =
                crate::ai_client::send_completion(provider, &cfg, &system_prompt, &user_prompt);
            if !cancel_bg.load(Ordering::Relaxed) {
                let _ = tx.send(AiJobResult {
                    provider_label: label,
                    outcome,
                });
            }
        });
        Self { cancel, rx }
    }

    pub fn try_poll(&self) -> Option<AiJobResult> {
        self.rx.try_recv().ok()
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
