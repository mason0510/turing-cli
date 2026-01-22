use crate::config::Config;
use crate::models::{ChatRequest, ChatResponse, Message};
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::time::Duration;

pub async fn chat_request(
    _client: &reqwest::Client,
    config: &Config,
    messages: &[Message],
    model: &str,
    stream: bool,
    temperature: Option<f32>,
) -> Result<String, Box<dyn std::error::Error>> {
    let request = ChatRequest {
        model: model.to_string(),
        messages: messages.to_vec(),
        stream: if stream { Some(true) } else { None },
        temperature,
    };

    let payload = serde_json::to_string(&request)?;

    // 如果是流式，使用 spawn + 逐行读取（避免 OOM）
    if stream {
        let mut cmd = Command::new("curl");
        cmd.arg("-X")
            .arg("POST")
            .arg(&config.base_url)
            .arg("-H")
            .arg("Content-Type: application/json")
            .arg("-H")
            .arg("Accept: text/event-stream")
            .arg("-s")
            .arg("-N") // 禁用缓冲，立即输出
            .arg("--max-time")
            .arg("300") // 与 Python stream 模式对齐
            .arg("--connect-timeout")
            .arg("30");

        if let Some(key) = &config.key {
            cmd.arg("-H")
                .arg(format!("Authorization: Bearer {}", key));
        }

        cmd.arg("-d")
            .arg(&payload)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = cmd.spawn()?;
        let stdout = child.stdout.take().ok_or("Failed to open stdout")?;
        let reader = BufReader::new(stdout);
        let mut full_content = String::new();
        let mut raw_response = String::new(); // 保存原始响应，用于错误检测

        for line in reader.lines() {
            let line = line?;
            raw_response.push_str(&line);
            raw_response.push('\n');

            if line.starts_with("data: ") {
                let json_str = &line[6..];
                if json_str.trim() == "[DONE]" {
                    // 收到 [DONE]，主动 kill curl
                    let _ = child.kill();
                    break;
                }

                // 简单 JSON 提取
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(json_str) {
                    if let Some(content) = value["choices"][0]["delta"]["content"].as_str() {
                        if !content.is_empty() {
                            print!("{}", content);
                            use std::io::Write;
                            std::io::stdout().flush().unwrap();
                            full_content.push_str(content);
                        }
                    }
                }
            }
        }

        // 等待进程结束（最多等 5 秒）
        let _ = child.try_wait();

        // 如果没有收到任何内容，检查是否有错误响应
        if full_content.is_empty() && !raw_response.is_empty() {
            // 尝试解析整个响应为 JSON（可能是单行 JSON error）
            let trimmed = raw_response.trim();
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed) {
                if let Some(error) = value.get("error") {
                    let msg = error["message"].as_str().unwrap_or("未知错误");
                    return Err(format!("API error: {}", msg).into());
                }
            }
            // 如果不是 JSON error，返回原始响应（可能是其他错误）
            if !trimmed.is_empty() {
                return Err(format!("API 返回异常: {}", trimmed).into());
            }
        }

        // 流式模式下内容已经实时打印了，返回空避免重复
        if !full_content.is_empty() {
            println!();
        }
        Ok(String::new())
    } else {
        // 非 stream 模式：保持原样（也可后续换 reqwest）
        let mut cmd = Command::new("curl");
        cmd.arg("-X")
            .arg("POST")
            .arg(&config.base_url)
            .arg("-H")
            .arg("Content-Type: application/json")
            .arg("-s")
            .arg("--max-time")
            .arg("120")
            .arg("--connect-timeout")
            .arg("30");

        if let Some(key) = &config.key {
            cmd.arg("-H")
                .arg(format!("Authorization: Bearer {}", key));
        }

        cmd.arg("-d").arg(&payload);

        let output = cmd.output()?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("curl error: {}", stderr).into());
        }

        let response_text = String::from_utf8(output.stdout)?;

        // 解析 JSON
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&response_text) {
            if let Some(error) = value.get("error") {
                let msg = error["message"].as_str().unwrap_or("未知错误");
                return Err(format!("API error: {}", msg).into());
            }

            if let Some(content) = value["choices"][0]["message"]["content"].as_str() {
                Ok(content.to_string())
            } else {
                Ok(String::new())
            }
        } else {
            Err("Invalid JSON response".into())
        }
    }
}

pub fn create_client() -> Result<reqwest::Client, Box<dyn std::error::Error>> {
    Ok(reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()?)
}
