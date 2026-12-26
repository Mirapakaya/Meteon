use crate::model::PageMeta;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantMessage {
    pub id: String,
    pub role: String,
    pub content: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AssistantState {
    pub provider: String,
    pub model: String,
    pub messages: Vec<AssistantMessage>,
    pub pending_consent_preview: Option<String>,
}

/// Filters pages allowed to be sent as AI context: NEVER includes encrypted or locked pages.
pub fn can_share_page_with_ai(page: &PageMeta) -> bool {
    !page.encrypted && !page.locked && page.is_live()
}

pub fn redact_secrets(text: &str) -> String {
    let mut out = text.to_string();
    for prefix in ["sk-", "gsk_", "AIza", "hf_"] {
        while let Some(pos) = out.find(prefix) {
            let end = out[pos..]
                .find(|c: char| c.is_whitespace() || c == '"' || c == '\'')
                .map(|d| pos + d)
                .unwrap_or(out.len());
            out.replace_range(pos..end, "[REDACTED]");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::PageKind;
    use std::collections::BTreeMap;

    #[test]
    fn blocks_locked_and_encrypted_pages_and_redacts_keys() {
        let locked = PageMeta {
            id: "1".into(),
            parent_id: None,
            title: "Locked".into(),
            icon: None,
            cover: None,
            kind: PageKind::Page,
            tags: Vec::new(),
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
            comments: Vec::new(),
        };
        assert!(!can_share_page_with_ai(&locked));
        assert_eq!(redact_secrets("key=sk-abc123456 end"), "key=[REDACTED] end");
    }
}
