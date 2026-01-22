use crate::api::chat_request;
use crate::config::{Config, resolve_model};
use crate::history::{load_latest_history, load_preferences, save_history};
use crate::models::Message;
use reqwest::Client;
use tokio::io::{AsyncBufReadExt, BufReader};

pub async fn interactive_mode(
    client: &Client,
    config: &Config,
    model: &str,
    continue_session: bool,
    temperature: Option<f32>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut messages: Vec<Message> = Vec::new();

    // 加载偏好文件
    if let Ok(prefs) = load_preferences() {
        if !prefs.is_empty() {
            messages.push(Message {
                role: "system".to_string(),
                content: format!("用户偏好：\n{}", prefs),
                image_url: None,
            });
            println!("○ Loaded: ~/.gchat/GCHAT.md");
        }
    }

    // 继续会话
    if continue_session {
        if let Ok(latest) = load_latest_history() {
            // 过滤掉 system 消息，避免重复
            let filtered: Vec<_> = latest.into_iter()
                .filter(|m| m.role != "system")
                .collect();
            messages.extend(filtered);
            println!("○ 继续上一次会话");
        }
    }

    println!();
    println!("  model: {}", model);
    println!("  session: {}", if continue_session { "continuing" } else { "new" });
    println!();

    let stdin = tokio::io::stdin();
    let mut reader = BufReader::new(stdin);
    let mut line = String::new();

    loop {
        print!("› ");
        use std::io::Write;
        std::io::stdout().flush().unwrap();

        line.clear();
        let n = reader.read_line(&mut line).await?;
        if n == 0 {
            break;
        }

        let prompt = line.trim();
        if prompt.is_empty() {
            continue;
        }

        if prompt == "exit" || prompt == "quit" {
            break;
        }

        // 添加用户消息
        messages.push(Message {
            role: "user".to_string(),
            content: prompt.to_string(),
            image_url: None,
        });

        // 调用 API（交互模式默认流式输出）
        let response = chat_request(client, config, &messages, model, true, temperature).await?;

        // 添加助手响应
        messages.push(Message {
            role: "assistant".to_string(),
            content: response,
            image_url: None,
        });

        // 保存历史
        save_history(&messages, model)?;
    }

    Ok(())
}
