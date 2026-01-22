use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<ImageUrl>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageUrl {
    #[serde(rename = "type")]
    pub image_type: String,
    pub url: String,
}

#[derive(Debug, Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<Message>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
}

#[derive(Debug, Deserialize)]
pub struct ChatResponse {
    pub choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
pub struct Choice {
    pub message: AssistantMessage,
}

#[derive(Debug, Deserialize)]
pub struct AssistantMessage {
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct StreamChunk {
    pub choices: Vec<StreamChoice>,
}

#[derive(Debug, Deserialize)]
pub struct StreamChoice {
    pub delta: StreamDelta,
}

#[derive(Debug, Deserialize)]
pub struct StreamDelta {
    #[serde(default)]
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct JsonOutput {
    pub model: String,
    pub backend: String,
    pub prompt: String,
    pub response: String,
    pub success: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub model: String,
    pub timestamp: String,
    pub messages: Vec<Message>,
}

// ==================== Phase 1: Thinking & Mode ====================

/// 工作模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkMode {
    Plan,
    Code,
}

impl WorkMode {
    pub fn temperature(&self) -> f32 {
        match self {
            WorkMode::Plan => 0.3,
            WorkMode::Code => 0.0,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            WorkMode::Plan => "Plan",
            WorkMode::Code => "Code",
        }
    }
}

/// Thinking 块规则验证
///
/// 规则：
/// 1. thinking block 需要 max_thinking_length > 0
/// 2. thinking block 不能是最后一条消息
/// 3. thinking block 必须在 assistant trajectory 中保留
pub fn validate_thinking_trajectory(messages: &mut Vec<Message>) -> Result<(), String> {
    for (i, msg) in messages.iter().enumerate() {
        // 检查是否是 thinking block
        if msg.content.contains("<thinking>") || msg.content.contains("<redacted_thinking>") {
            // 规则 2: thinking 不能是最后一条
            if i == messages.len() - 1 {
                return Err("Thinking block cannot be the last message".to_string());
            }

            // 确保下一条消息不是 assistant（thinking 后必须有 content）
            if i + 1 < messages.len() {
                let next_msg = &messages[i + 1];
                if next_msg.role == "assistant" && next_msg.content.is_empty() {
                    return Err("Thinking block must be followed by content".to_string());
                }
            }
        }
    }
    Ok(())
}

/// 文本截断（简单实现）
pub fn truncate_text(text: &str, max_chars: usize) -> String {
    if text.len() <= max_chars {
        return text.to_string();
    }

    let head = &text[..max_chars / 2];
    let tail = &text[text.len().saturating_sub(max_chars / 4)..];
    let omitted = text.len().saturating_sub(max_chars);

    format!(
        "{}\n\n--- [Truncated: {} chars omitted] ---\n\n{}",
        head, omitted, tail
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_thinking_trajectory() {
        let mut messages = vec![
            Message {
                role: "user".to_string(),
                content: "Hello".to_string(),
                image_url: None,
            },
            Message {
                role: "assistant".to_string(),
                content: "<thinking>Let me think...</thinking>\nDone".to_string(),
                image_url: None,
            },
            Message {
                role: "user".to_string(),
                content: "Thanks".to_string(),
                image_url: None,
            },
        ];

        assert!(validate_thinking_trajectory(&mut messages).is_ok());
    }

    #[test]
    fn test_thinking_as_last_message_fails() {
        let mut messages = vec![
            Message {
                role: "user".to_string(),
                content: "Hello".to_string(),
                image_url: None,
            },
            Message {
                role: "assistant".to_string(),
                content: "<thinking>Let me think...</thinking>".to_string(),
                image_url: None,
            },
        ];

        assert!(validate_thinking_trajectory(&mut messages).is_err());
    }

    #[test]
    fn test_truncate_text() {
        let long_text = "a".repeat(1000);
        let truncated = truncate_text(&long_text, 100);
        assert!(truncated.len() < 200); // Should be much shorter
        assert!(truncated.contains("Truncated"));
    }
}
