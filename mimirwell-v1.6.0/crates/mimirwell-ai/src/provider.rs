use mimirwell_core::models::{AiConfig, AiTestResult};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

pub struct AiClient {
    cfg: AiConfig,
    agent: ureq::Agent,
}

impl AiClient {
    pub fn new(cfg: AiConfig) -> Result<Self, String> {
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(cfg.timeout_secs.max(5)))
            .build();
        Ok(Self { cfg, agent })
    }

    pub fn config(&self) -> &AiConfig {
        &self.cfg
    }

    pub fn is_enabled(&self) -> bool {
        self.cfg.enabled && !self.cfg.model.trim().is_empty()
    }

    pub fn complete(&self, system_prompt: &str, user_prompt: &str) -> Result<String, String> {
        self.complete_inner(system_prompt, user_prompt, false)
    }

    pub fn complete_json(&self, system_prompt: &str, user_prompt: &str) -> Result<String, String> {
        self.complete_inner(system_prompt, user_prompt, true)
    }

    pub fn complete_json_with_image(
        &self,
        system_prompt: &str,
        user_prompt: &str,
        image_bytes: &[u8],
        mime_type: &str,
    ) -> Result<String, String> {
        if !self.cfg.enabled {
            return Err("AI is disabled in Vault & Data Hub -> AI Settings.".into());
        }
        use base64::{engine::general_purpose::STANDARD, Engine as _};
        let b64 = STANDARD.encode(image_bytes);
        let base = self.cfg.base_url.trim().trim_end_matches('/');
        let is_cloud = self.cfg.provider != "ollama";
        let sys_buf;
        let usr_buf;
        let (sys, usr) = if is_cloud {
            sys_buf = redact_pii_for_cloud(system_prompt);
            usr_buf = redact_pii_for_cloud(user_prompt);
            (sys_buf.as_str(), usr_buf.as_str())
        } else {
            (system_prompt, user_prompt)
        };
        match self.cfg.provider.as_str() {
            "ollama" => {
                let mut req = self.agent.post(&format!("{base}/api/chat"));
                if !self.cfg.api_key.is_empty() {
                    req = req.set("Authorization", &format!("Bearer {}", self.cfg.api_key));
                }
                let val = Self::parse_resp(req.send_json(json!({
                    "model": self.cfg.model,
                    "stream": false,
                    "format": "json",
                    "messages": [
                        { "role": "system", "content": sys },
                        { "role": "user", "content": usr, "images": [b64] }
                    ]
                })))?;
                val["message"]["content"]
                    .as_str()
                    .map(String::from)
                    .ok_or_else(|| "Missing message.content in Ollama vision response".into())
            }
            "openai" => {
                let mut req = self.agent.post(&format!("{base}/v1/chat/completions"));
                if !self.cfg.api_key.is_empty() {
                    req = req.set("Authorization", &format!("Bearer {}", self.cfg.api_key));
                }
                let data_uri = format!("data:{mime_type};base64,{b64}");
                let val = Self::parse_resp(req.send_json(json!({
                    "model": self.cfg.model,
                    "temperature": 0.1,
                    "messages": [
                        { "role": "system", "content": sys },
                        {
                            "role": "user",
                            "content": [
                                { "type": "text", "text": usr },
                                { "type": "image_url", "image_url": { "url": data_uri } }
                            ]
                        }
                    ]
                })))?;
                val["choices"][0]["message"]["content"]
                    .as_str()
                    .map(String::from)
                    .ok_or_else(|| "Missing choices[0].message.content".into())
            }
            "anthropic" => {
                let endpoint = if base.is_empty() { "https://api.anthropic.com" } else { base };
                let req = self
                    .agent
                    .post(&format!("{endpoint}/v1/messages"))
                    .set("x-api-key", &self.cfg.api_key)
                    .set("anthropic-version", "2023-06-01");
                let val = Self::parse_resp(req.send_json(json!({
                    "model": self.cfg.model,
                    "max_tokens": 1024,
                    "system": sys,
                    "messages": [{
                        "role": "user",
                        "content": [
                            { "type": "image", "source": { "type": "base64", "media_type": mime_type, "data": b64 } },
                            { "type": "text", "text": usr }
                        ]
                    }]
                })))?;
                val["content"][0]["text"]
                    .as_str()
                    .map(String::from)
                    .ok_or_else(|| "Missing content[0].text in Anthropic vision response".into())
            }
            "gemini" => {
                let endpoint = if base.is_empty() { "https://generativelanguage.googleapis.com" } else { base };
                let url = format!("{endpoint}/v1beta/models/{}:generateContent", self.cfg.model);
                let req = self.agent.post(&url).set("x-goog-api-key", &self.cfg.api_key);
                let val = Self::parse_resp(req.send_json(json!({
                    "systemInstruction": { "parts": [{ "text": sys }] },
                    "contents": [{
                        "role": "user",
                        "parts": [
                            { "inlineData": { "mimeType": mime_type, "data": b64 } },
                            { "text": usr }
                        ]
                    }]
                })))?;
                val["candidates"][0]["content"]["parts"][0]["text"]
                    .as_str()
                    .map(String::from)
                    .ok_or_else(|| "Missing candidates[0].content.parts[0].text".into())
            }
            other => Err(format!("Unsupported AI provider: {other}")),
        }
    }

    fn complete_inner(&self, system_prompt: &str, user_prompt: &str, json_mode: bool) -> Result<String, String> {
        if !self.cfg.enabled {
            return Err("AI is disabled in Vault & Data Hub -> AI Settings.".into());
        }
        let is_cloud = self.cfg.provider != "ollama";
        let sys_buf;
        let usr_buf;
        let (sys, usr) = if is_cloud {
            sys_buf = redact_pii_for_cloud(system_prompt);
            usr_buf = redact_pii_for_cloud(user_prompt);
            (sys_buf.as_str(), usr_buf.as_str())
        } else {
            (system_prompt, user_prompt)
        };
        let base = self.cfg.base_url.trim().trim_end_matches('/');
        match self.cfg.provider.as_str() {
            "ollama" => self.call_ollama(base, sys, usr, json_mode),
            "openai" => self.call_openai_compat(base, sys, usr),
            "anthropic" => self.call_anthropic(base, sys, usr),
            "gemini" => self.call_gemini(base, sys, usr),
            other => Err(format!("Unsupported AI provider: {other}")),
        }
    }

    pub fn test_connection(&self) -> AiTestResult {
        let started = Instant::now();
        let mut test_cfg = self.cfg.clone();
        test_cfg.enabled = true;
        let client = match Self::new(test_cfg) {
            Ok(c) => c,
            Err(e) => {
                return AiTestResult {
                    ok: false,
                    latency_ms: started.elapsed().as_millis() as u64,
                    reply: String::new(),
                    error: Some(e),
                };
            }
        };
        match client.complete("Reply with exactly: OK", "Connectivity check. Reply with OK.") {
            Ok(reply) => AiTestResult {
                ok: true,
                latency_ms: started.elapsed().as_millis() as u64,
                reply: reply.trim().chars().take(120).collect(),
                error: None,
            },
            Err(err) => AiTestResult {
                ok: false,
                latency_ms: started.elapsed().as_millis() as u64,
                reply: String::new(),
                error: Some(err),
            },
        }
    }

    pub fn list_models(&self) -> Result<Vec<String>, String> {
        let base = self.cfg.base_url.trim().trim_end_matches('/');
        match self.cfg.provider.as_str() {
            "ollama" => {
                let resp = self
                    .agent
                    .get(&format!("{base}/api/tags"))
                    .call()
                    .map_err(|e| format!("Ollama unreachable: {e}"))?;
                let val: Value = resp
                    .into_json()
                    .map_err(|e| format!("Invalid Ollama tags JSON: {e}"))?;
                let models = val["models"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|m| m["name"].as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();
                Ok(models)
            }
            "openai" => {
                let mut req = self.agent.get(&format!("{base}/v1/models"));
                if !self.cfg.api_key.is_empty() {
                    req = req.set("Authorization", &format!("Bearer {}", self.cfg.api_key));
                }
                let resp = req
                    .call()
                    .map_err(|e| format!("Endpoint unreachable: {e}"))?;
                let val: Value = resp
                    .into_json()
                    .map_err(|e| format!("Invalid models JSON: {e}"))?;
                let models = val["data"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|m| m["id"].as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();
                Ok(models)
            }
            "anthropic" => Ok(vec![
                "claude-sonnet-4-5".into(),
                "claude-haiku-4-5".into(),
            ]),
            "gemini" => Ok(vec![
                "gemini-2.5-flash".into(),
                "gemini-2.5-pro".into(),
            ]),
            other => Err(format!("Unsupported provider: {other}")),
        }
    }

    fn parse_resp(res: std::result::Result<ureq::Response, ureq::Error>) -> Result<Value, String> {
        match res {
            Ok(resp) => resp
                .into_json::<Value>()
                .map_err(|e| format!("Invalid JSON response: {e}")),
            Err(ureq::Error::Status(code, resp)) => {
                let msg = resp.into_string().unwrap_or_default();
                let short: String = msg.chars().take(400).collect();
                Err(format!("HTTP {code}: {}", redact_pii_for_cloud(&short)))
            }
            Err(ureq::Error::Transport(t)) => {
                Err(format!("Network error: {}", redact_pii_for_cloud(&t.to_string())))
            }
        }
    }

    fn call_ollama(&self, base: &str, sys: &str, usr: &str, json_mode: bool) -> Result<String, String> {
        let mut req = self.agent.post(&format!("{base}/api/chat"));
        if !self.cfg.api_key.is_empty() {
            req = req.set("Authorization", &format!("Bearer {}", self.cfg.api_key));
        }
        let mut body = json!({
            "model": self.cfg.model,
            "stream": false,
            "think": false,
            "options": { "temperature": 0.1, "num_ctx": 8192 },
            "messages": [
                { "role": "system", "content": sys },
                { "role": "user", "content": usr }
            ]
        });
        if json_mode {
            body["format"] = json!("json");
        }
        let val = Self::parse_resp(req.send_json(body))?;
        val["message"]["content"]
            .as_str()
            .map(String::from)
            .ok_or_else(|| "Missing message.content in Ollama response".into())
    }

    fn call_openai_compat(&self, base: &str, sys: &str, usr: &str) -> Result<String, String> {
        let mut req = self.agent.post(&format!("{base}/v1/chat/completions"));
        if !self.cfg.api_key.is_empty() {
            req = req.set("Authorization", &format!("Bearer {}", self.cfg.api_key));
        }
        let val = Self::parse_resp(req.send_json(json!({
            "model": self.cfg.model,
            "temperature": 0.1,
            "messages": [
                { "role": "system", "content": sys },
                { "role": "user", "content": usr }
            ]
        })))?;
        val["choices"][0]["message"]["content"]
            .as_str()
            .map(String::from)
            .ok_or_else(|| "Missing choices[0].message.content".into())
    }

    fn call_anthropic(&self, base: &str, sys: &str, usr: &str) -> Result<String, String> {
        let endpoint = if base.is_empty() { "https://api.anthropic.com" } else { base };
        let req = self
            .agent
            .post(&format!("{endpoint}/v1/messages"))
            .set("x-api-key", &self.cfg.api_key)
            .set("anthropic-version", "2023-06-01");
        let val = Self::parse_resp(req.send_json(json!({
            "model": self.cfg.model,
            "max_tokens": 2048,
            "system": sys,
            "messages": [{ "role": "user", "content": usr }]
        })))?;
        val["content"][0]["text"]
            .as_str()
            .map(String::from)
            .ok_or_else(|| "Missing content[0].text in Anthropic response".into())
    }

    fn call_gemini(&self, base: &str, sys: &str, usr: &str) -> Result<String, String> {
        let endpoint = if base.is_empty() {
            "https://generativelanguage.googleapis.com"
        } else {
            base
        };
        let url = format!("{endpoint}/v1beta/models/{}:generateContent", self.cfg.model);
        let req = self
            .agent
            .post(&url)
            .set("x-goog-api-key", &self.cfg.api_key);
        let val = Self::parse_resp(req.send_json(json!({
            "systemInstruction": { "parts": [{ "text": sys }] },
            "contents": [{ "role": "user", "parts": [{ "text": usr }] }]
        })))?;
        val["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .map(String::from)
            .ok_or_else(|| "Missing candidates[0].content.parts[0].text".into())
    }
}

/// Redacts sensitive identifiers (URL credentials, emails, SSN-like tokens, and 6+ digit account/card numbers)
/// before sending prompts to external cloud LLM endpoints. Preserves dates (`YYYY-MM-DD`) and dollar amounts.
pub fn redact_pii_for_cloud(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let n = chars.len();
    let mut i = 0;

    while i < n {
        let is_https = i + 8 < n && chars[i..i + 8].iter().collect::<String>().eq_ignore_ascii_case("https://");
        let is_http = !is_https && i + 7 < n && chars[i..i + 7].iter().collect::<String>().eq_ignore_ascii_case("http://");
        if is_https || is_http {
            let scheme_len = if is_https { 8 } else { 7 };
            let scheme_out = if is_https { "https://[REDACTED]@" } else { "http://[REDACTED]@" };
            let mut j = i + scheme_len;
            let mut at_pos = None;
            while j < n
                && !chars[j].is_whitespace()
                && !matches!(chars[j], '/' | '"' | '\'' | '?' | '#' | ')' | '>' | ',')
            {
                if chars[j] == '@' {
                    at_pos = Some(j);
                    break;
                }
                j += 1;
            }
            if let Some(at) = at_pos {
                out.push_str(scheme_out);
                i = at + 1;
                continue;
            }
        }

        if chars[i] == '@' && !out.is_empty() {
            let prev_ok = out.chars().last().map(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-').unwrap_or(false);
            if prev_ok {
                while let Some(c) = out.chars().last() {
                    if c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-' || c == '+' {
                        out.pop();
                    } else {
                        break;
                    }
                }
                let mut j = i + 1;
                while j < n && (chars[j].is_ascii_alphanumeric() || chars[j] == '.' || chars[j] == '-') {
                    j += 1;
                }
                out.push_str("[EMAIL]");
                i = j;
                continue;
            }
        }

        if i + 11 <= n
            && chars[i..i + 3].iter().all(|c| c.is_ascii_digit())
            && chars[i + 3] == '-'
            && chars[i + 4..i + 6].iter().all(|c| c.is_ascii_digit())
            && chars[i + 6] == '-'
            && chars[i + 7..i + 11].iter().all(|c| c.is_ascii_digit())
            && (i == 0 || !chars[i - 1].is_ascii_digit())
            && (i + 11 == n || !chars[i + 11].is_ascii_digit())
        {
            out.push_str("[SSN]");
            i += 11;
            continue;
        }

        if chars[i].is_ascii_digit() {
            let mut j = i;
            let mut digit_count = 0usize;
            while j < n && (chars[j].is_ascii_digit() || chars[j] == '-') {
                if chars[j].is_ascii_digit() {
                    digit_count += 1;
                }
                j += 1;
            }
            let slice: String = chars[i..j].iter().collect();
            let is_iso_date = slice.len() == 10 && chars[i + 4] == '-' && chars[i + 7] == '-';
            if is_iso_date {
                out.push_str(&slice);
                i = j;
                continue;
            }
            let has_currency_prefix = matches!(out.chars().last(), Some('$' | '€' | '£'));
            let is_decimal_money = !slice.contains('-')
                && j + 1 < n
                && chars[j] == '.'
                && chars[j + 1].is_ascii_digit();
            if digit_count >= 6 && !has_currency_prefix && !is_decimal_money {
                out.push_str("[ACCT_ID]");
                i = j;
                continue;
            }
        }

        out.push(chars[i]);
        i += 1;
    }
    out
}

#[cfg(test)]
mod pii_tests {
    use super::redact_pii_for_cloud;

    #[test]
    fn redacts_urls_emails_ssns_and_account_numbers_preserving_dates_and_amounts() {
        let raw = "Sync https://u123:secret@bridge.org and http://user2:pw2@local.test/v1?x=1 user@example.com SSN 123-45-6789 Acct 4111-1111-1111-1111 Num 98765432 on 2026-12-13 for $1234.56 and NetWorth $1624150.00 / $250000 and 1624150.50 USD";
        let scrubbed = redact_pii_for_cloud(raw);
        assert!(!scrubbed.contains("secret"));
        assert!(!scrubbed.contains("pw2"));
        assert!(!scrubbed.contains("user@example.com"));
        assert!(!scrubbed.contains("123-45-6789"));
        assert!(!scrubbed.contains("4111-1111-1111-1111"));
        assert!(!scrubbed.contains("98765432"));
        assert!(scrubbed.contains("2026-12-13"));
        assert!(scrubbed.contains("$1234.56"));
        assert!(scrubbed.contains("$1624150.00"));
        assert!(scrubbed.contains("$250000"));
        assert!(scrubbed.contains("1624150.50"));
    }
}
