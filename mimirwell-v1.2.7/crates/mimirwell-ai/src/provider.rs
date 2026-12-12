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

    fn complete_inner(&self, system_prompt: &str, user_prompt: &str, json_mode: bool) -> Result<String, String> {
        if !self.cfg.enabled {
            return Err("AI is disabled in Vault & Data Hub -> AI Settings.".into());
        }
        let base = self.cfg.base_url.trim().trim_end_matches('/');
        match self.cfg.provider.as_str() {
            "ollama" => self.call_ollama(base, system_prompt, user_prompt, json_mode),
            "openai" => self.call_openai_compat(base, system_prompt, user_prompt),
            "anthropic" => self.call_anthropic(base, system_prompt, user_prompt),
            "gemini" => self.call_gemini(base, system_prompt, user_prompt),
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
            Err(ureq::Error::Status(code, resp)) => Err(format!(
                "HTTP {code}: {}",
                resp.into_string().unwrap_or_default()
            )),
            Err(ureq::Error::Transport(t)) => Err(format!("Network error: {t}")),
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
            "options": { "temperature": 0.1 },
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
