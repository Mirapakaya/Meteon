use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::model::PageMeta;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum AiProvider {
    Anthropic,
    OpenAi,
    Gemini,
    OpenRouter,
    Groq,
    Qwen,
    DeepSeek,
    Mistral,
    Ollama,
    LmStudio,
}

impl AiProvider {
    pub const ALL: &'static [AiProvider] = &[
        AiProvider::Anthropic,
        AiProvider::OpenAi,
        AiProvider::Gemini,
        AiProvider::OpenRouter,
        AiProvider::Groq,
        AiProvider::Qwen,
        AiProvider::DeepSeek,
        AiProvider::Mistral,
        AiProvider::Ollama,
        AiProvider::LmStudio,
    ];

    pub fn id(self) -> &'static str {
        match self {
            AiProvider::Anthropic => "anthropic",
            AiProvider::OpenAi => "openai",
            AiProvider::Gemini => "gemini",
            AiProvider::OpenRouter => "openrouter",
            AiProvider::Groq => "groq",
            AiProvider::Qwen => "qwen",
            AiProvider::DeepSeek => "deepseek",
            AiProvider::Mistral => "mistral",
            AiProvider::Ollama => "ollama",
            AiProvider::LmStudio => "lmstudio",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AiProvider::Anthropic => "Anthropic",
            AiProvider::OpenAi => "OpenAI",
            AiProvider::Gemini => "Gemini",
            AiProvider::OpenRouter => "OpenRouter",
            AiProvider::Groq => "Groq",
            AiProvider::Qwen => "Qwen",
            AiProvider::DeepSeek => "DeepSeek",
            AiProvider::Mistral => "Mistral",
            AiProvider::Ollama => "Ollama (local)",
            AiProvider::LmStudio => "LM Studio (local)",
        }
    }

    pub fn default_base_url(self) -> &'static str {
        match self {
            AiProvider::Anthropic => "https://api.anthropic.com",
            AiProvider::OpenAi => "https://api.openai.com/v1",
            AiProvider::Gemini => "https://generativelanguage.googleapis.com/v1beta",
            AiProvider::OpenRouter => "https://openrouter.ai/api/v1",
            AiProvider::Groq => "https://api.groq.com/openai/v1",
            AiProvider::Qwen => "https://dashscope-intl.aliyuncs.com/compatible-mode/v1",
            AiProvider::DeepSeek => "https://api.deepseek.com/v1",
            AiProvider::Mistral => "https://api.mistral.ai/v1",
            AiProvider::Ollama => "http://127.0.0.1:11434/v1",
            AiProvider::LmStudio => "http://127.0.0.1:1234/v1",
        }
    }

    pub fn is_local(self) -> bool {
        matches!(self, AiProvider::Ollama | AiProvider::LmStudio)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProviderConfig {
    /// Never serialize API keys into vault `workspace.json`.
    /// Keys live in app-private storage outside the vault (Keystore bridge in Phase 8).
    #[serde(default, skip_serializing)]
    pub api_key: String,
    pub model: String,
    pub base_url: String,
}

/// Separate app-private secrets map stored outside any vault folder.
pub fn load_provider_secrets(
    config_dir: &std::path::Path,
) -> std::collections::BTreeMap<String, String> {
    let path = config_dir.join("provider_secrets.json");
    std::fs::read(&path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn save_provider_secrets(
    config_dir: &std::path::Path,
    secrets: &std::collections::BTreeMap<String, String>,
) -> std::io::Result<()> {
    std::fs::create_dir_all(config_dir)?;
    let path = config_dir.join("provider_secrets.json");
    let bytes = serde_json::to_vec_pretty(secrets)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    crate::storage::atomic_write_bytes(&path, &bytes).map_err(std::io::Error::other)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantMessage {
    pub id: String,
    pub role: String,
    pub content: String,
    pub created_at: i64,
    pub provider: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantConversation {
    pub id: String,
    pub title: String,
    pub messages: Vec<AssistantMessage>,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsentPreview {
    pub provider: String,
    pub model: String,
    pub page_titles: Vec<String>,
    pub char_count: usize,
    pub excluded_sensitive_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AssistantState {
    pub enabled: bool,
    pub provider: String,
    pub model: String,
    pub base_url: String,
    #[serde(default)]
    pub provider_configs: BTreeMap<String, ProviderConfig>,
    pub messages: Vec<AssistantMessage>,
    #[serde(default)]
    pub conversations: Vec<AssistantConversation>,
    pub pending_consent: Option<ConsentPreview>,
}

impl AssistantState {
    pub fn config_for(&self, provider: AiProvider) -> ProviderConfig {
        self.provider_configs
            .get(provider.id())
            .cloned()
            .unwrap_or_else(|| ProviderConfig {
                api_key: String::new(),
                model: String::new(),
                base_url: provider.default_base_url().to_string(),
            })
    }

    pub fn set_config(&mut self, provider: AiProvider, cfg: ProviderConfig) {
        self.provider_configs.insert(provider.id().to_string(), cfg);
        self.provider = provider.label().to_string();
    }
}

/// Only retry transient rate-limit and upstream overload/server errors.
pub fn should_retry_status(status: u16) -> bool {
    matches!(status, 429 | 500 | 502 | 503 | 504 | 529)
}

/// Never send locked or encrypted pages to external AI providers.
pub fn can_share_page_with_ai(page: &PageMeta) -> bool {
    !page.locked && !page.encrypted
}

pub fn build_consent_preview(
    provider: &str,
    model: &str,
    pages: &[&PageMeta],
    user_text: &str,
) -> ConsentPreview {
    let mut page_titles = Vec::new();
    let mut excluded_sensitive_count = 0;
    for p in pages {
        if can_share_page_with_ai(p) {
            page_titles.push(p.display_title().to_string());
        } else {
            excluded_sensitive_count += 1;
        }
    }
    ConsentPreview {
        provider: provider.to_string(),
        model: model.to_string(),
        page_titles,
        char_count: user_text.chars().count(),
        excluded_sensitive_count,
    }
}

/// Strip potential secret tokens before copying error details.
pub fn redact_secrets(input: &str) -> String {
    input
        .split_whitespace()
        .map(|tok| {
            if tok.starts_with("sk-")
                || tok.starts_with("AIza")
                || tok.starts_with("gsk_")
                || tok.starts_with("ghp_")
                || tok.starts_with("Bearer")
            {
                "[REDACTED]"
            } else {
                tok
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::PageKind;

    #[test]
    fn blocks_locked_and_encrypted_pages_and_redacts_keys() {
        let locked = PageMeta {
            id: "1".into(),
            parent_id: None,
            title: "Secret".into(),
            icon: None,
            cover: None,
            kind: PageKind::Page,
            tags: vec![],
            favorite: false,
            locked: true,
            encrypted: false,
            archived_at: None,
            trashed_at: None,
            daily_date: None,
            order: 0,
            created_at: 0,
            updated_at: 0,
            last_opened_at: None,
            extra_frontmatter: BTreeMap::new(),
            file_path: None,
            comments: vec![],
            small_text: false,
            full_width: false,
            font: None,
        };
        assert!(!can_share_page_with_ai(&locked));
        let preview = build_consent_preview("Ollama", "local", &[&locked], "hello");
        assert_eq!(preview.excluded_sensitive_count, 1);
        assert!(preview.page_titles.is_empty());
        assert_eq!(
            redact_secrets("error with sk-1234567890 token"),
            "error with [REDACTED] token"
        );
    }

    #[test]
    fn retry_policy_and_per_provider_configs_work() {
        assert!(should_retry_status(429));
        assert!(should_retry_status(503));
        assert!(should_retry_status(529));
        assert!(!should_retry_status(400));
        assert!(!should_retry_status(401));
        assert!(!should_retry_status(403));
        assert!(!should_retry_status(404));

        let mut st = AssistantState::default();
        st.set_config(
            AiProvider::Qwen,
            ProviderConfig {
                api_key: "sk-test".into(),
                model: "qwen-plus".into(),
                base_url: AiProvider::Qwen.default_base_url().into(),
            },
        );
        st.set_config(
            AiProvider::OpenAi,
            ProviderConfig {
                api_key: "sk-other".into(),
                model: "gpt-4o-mini".into(),
                base_url: AiProvider::OpenAi.default_base_url().into(),
            },
        );
        assert_eq!(st.config_for(AiProvider::Qwen).model, "qwen-plus");
        assert_eq!(st.config_for(AiProvider::OpenAi).model, "gpt-4o-mini");
    }
}
