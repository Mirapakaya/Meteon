use std::time::Duration;

use meteon_core::assistant::{AiProvider, ProviderConfig, redact_secrets, should_retry_status};
use serde_json::{Value, json};

/// Execute a real HTTPS completion request strictly after explicit user consent.
/// Supports OpenAI-compatible providers, Anthropic `/v1/messages`, and Gemini `generateContent`.
/// Retries transient 429/500/502/503/504/529 responses up to 3 times with exponential backoff.
pub fn send_completion(
    provider: AiProvider,
    cfg: &ProviderConfig,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String, String> {
    if !provider.is_local() && cfg.api_key.trim().is_empty() {
        return Err(format!(
            "No API key configured for {}. Open Settings → Assistant to add one.",
            provider.label()
        ));
    }
    let model = if cfg.model.trim().is_empty() {
        default_model(provider)
    } else {
        cfg.model.trim()
    };
    let base = if cfg.base_url.trim().is_empty() {
        provider.default_base_url()
    } else {
        cfg.base_url.trim_end_matches('/')
    };

    let (url, body, auth_header) = build_request(
        provider,
        base,
        model,
        cfg.api_key.trim(),
        system_prompt,
        user_prompt,
    );
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(45))
        .build();

    let mut attempt = 0u32;
    loop {
        let mut req = agent.post(&url).set("Content-Type", "application/json");
        if let Some((k, v)) = &auth_header {
            req = req.set(k, v);
        }
        if provider == AiProvider::Anthropic {
            req = req.set("anthropic-version", "2023-06-01");
        }
        match req.send_json(body.clone()) {
            Ok(resp) => {
                let parsed: Value = resp
                    .into_json()
                    .map_err(|e| redact_secrets(&format!("Invalid JSON response: {e}")))?;
                return extract_reply(provider, &parsed)
                    .ok_or_else(|| "Provider returned an empty response.".to_string());
            }
            Err(ureq::Error::Status(code, resp)) => {
                let text = resp.into_string().unwrap_or_default();
                if attempt < 3 && should_retry_status(code) {
                    attempt += 1;
                    std::thread::sleep(Duration::from_millis(500 * (1u64 << attempt)));
                    continue;
                }
                return Err(redact_secrets(&format!(
                    "{} returned HTTP {code}: {}",
                    provider.label(),
                    text.chars().take(240).collect::<String>()
                )));
            }
            Err(ureq::Error::Transport(t)) => {
                if attempt < 2 {
                    attempt += 1;
                    std::thread::sleep(Duration::from_millis(400 * (1u64 << attempt)));
                    continue;
                }
                return Err(redact_secrets(&format!("Network error: {t}")));
            }
        }
    }
}

fn default_model(provider: AiProvider) -> &'static str {
    match provider {
        AiProvider::Anthropic => "claude-3-5-haiku-latest",
        AiProvider::OpenAi => "gpt-4o-mini",
        AiProvider::Gemini => "gemini-2.0-flash",
        AiProvider::OpenRouter => "openrouter/auto",
        AiProvider::Groq => "llama-3.3-70b-versatile",
        AiProvider::Qwen => "qwen-plus",
        AiProvider::DeepSeek => "deepseek-chat",
        AiProvider::Mistral => "mistral-small-latest",
        AiProvider::Ollama => "llama3.2",
        AiProvider::LmStudio => "local-model",
    }
}

pub fn build_request(
    provider: AiProvider,
    base_url: &str,
    model: &str,
    api_key: &str,
    system_prompt: &str,
    user_prompt: &str,
) -> (String, Value, Option<(String, String)>) {
    match provider {
        AiProvider::Anthropic => (
            format!("{base_url}/v1/messages"),
            json!({
                "model": model,
                "max_tokens": 1024,
                "system": system_prompt,
                "messages": [{ "role": "user", "content": user_prompt }],
            }),
            Some(("x-api-key".into(), api_key.into())),
        ),
        AiProvider::Gemini => (
            format!("{base_url}/models/{model}:generateContent?key={api_key}"),
            json!({
                "contents": [{
                    "role": "user",
                    "parts": [{ "text": format!("{system_prompt}\n\n{user_prompt}") }]
                }]
            }),
            None,
        ),
        _ => (
            format!("{base_url}/chat/completions"),
            json!({
                "model": model,
                "messages": [
                    { "role": "system", "content": system_prompt },
                    { "role": "user", "content": user_prompt }
                ]
            }),
            if api_key.is_empty() {
                None
            } else {
                Some(("Authorization".into(), format!("Bearer {api_key}")))
            },
        ),
    }
}

pub fn extract_reply(provider: AiProvider, json: &Value) -> Option<String> {
    match provider {
        AiProvider::Anthropic => json
            .get("content")
            .and_then(Value::as_array)
            .and_then(|arr| arr.first())
            .and_then(|c| c.get("text"))
            .and_then(Value::as_str)
            .map(str::to_string),
        AiProvider::Gemini => json
            .get("candidates")
            .and_then(Value::as_array)
            .and_then(|arr| arr.first())
            .and_then(|c| c.get("content"))
            .and_then(|c| c.get("parts"))
            .and_then(Value::as_array)
            .and_then(|p| p.first())
            .and_then(|t| t.get("text"))
            .and_then(Value::as_str)
            .map(str::to_string),
        _ => json
            .get("choices")
            .and_then(Value::as_array)
            .and_then(|arr| arr.first())
            .and_then(|c| c.get("message"))
            .and_then(|m| m.get("content"))
            .and_then(Value::as_str)
            .map(str::to_string),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_and_parses_openai_anthropic_and_gemini_payloads() {
        let (u, b, h) = build_request(
            AiProvider::OpenAi,
            "https://api.openai.com/v1",
            "gpt-4o-mini",
            "sk-test",
            "sys",
            "hi",
        );
        assert!(u.ends_with("/chat/completions"));
        assert!(h.is_some());
        assert_eq!(b["model"], "gpt-4o-mini");
        assert_eq!(
            extract_reply(
                AiProvider::OpenAi,
                &json!({"choices":[{"message":{"content":"hello"}}]})
            )
            .as_deref(),
            Some("hello")
        );

        let (au, _, ah) = build_request(
            AiProvider::Anthropic,
            "https://api.anthropic.com",
            "claude-3-5-haiku-latest",
            "sk-ant",
            "sys",
            "hi",
        );
        assert!(au.ends_with("/v1/messages"));
        assert_eq!(ah.unwrap().0, "x-api-key");
        assert_eq!(
            extract_reply(
                AiProvider::Anthropic,
                &json!({"content":[{"text":"claude reply"}]})
            )
            .as_deref(),
            Some("claude reply")
        );

        let (gu, _, gh) = build_request(
            AiProvider::Gemini,
            "https://generativelanguage.googleapis.com/v1beta",
            "gemini-2.0-flash",
            "AIzaKey",
            "sys",
            "hi",
        );
        assert!(gu.contains(":generateContent"));
        assert!(gh.is_none());
        assert_eq!(
            extract_reply(
                AiProvider::Gemini,
                &json!({"candidates":[{"content":{"parts":[{"text":"gemini reply"}]}}]})
            )
            .as_deref(),
            Some("gemini reply")
        );
    }
}
