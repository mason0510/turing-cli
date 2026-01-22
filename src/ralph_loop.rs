use crate::api::chat_request;
use crate::config::Config;
use crate::history;
use crate::models::Message;
use reqwest::Client;
use std::fs;
use std::io::{self, Write as _};

/// Ralph Loop 执行结果
#[derive(Debug)]
pub struct RalphLoopResult {
    pub success: bool,
    pub iterations: usize,
    pub final_output: String,
    pub messages: Vec<Message>,
}

/// Ralph Loop 核心执行函数
///
/// 基于 Geoffrey Huntley 的 5 行 Bash 循环和 Anthropic Ralph-Wiggum 插件的轻量化实现
///
/// # 参数
/// - `client`: HTTP 客户端
/// - `config`: API 配置
/// - `task_file`: 任务描述文件路径
/// - `completion_promise`: 完成标志字符串
/// - `max_iterations`: 最大迭代次数
/// - `model`: AI 模型名称
/// - `temperature`: 温度参数
/// - `verbose`: 是否显示详细日志
///
/// # 返回
/// - `Ok(RalphLoopResult)`: 执行结果
/// - `Err`: 文件读取或 API 调用错误
pub async fn run_ralph_loop(
    client: &Client,
    config: &Config,
    task_file: &str,
    completion_promise: &str,
    max_iterations: usize,
    model: &str,
    temperature: Option<f32>,
    verbose: bool,
) -> Result<RalphLoopResult, Box<dyn std::error::Error>> {
    // 1. 读取任务文件
    if verbose {
        println!("📄 读取任务文件: {}", task_file);
    }

    let task_content = fs::read_to_string(task_file)
        .map_err(|e| format!("无法读取任务文件 {}: {}", task_file, e))?;

    if task_content.trim().is_empty() {
        return Err("任务文件为空".into());
    }

    if verbose {
        println!("📋 完成标志: \"{}\"", completion_promise);
        println!("🔢 最大迭代次数: {}", max_iterations);
        println!("🤖 模型: {}", model);
        if let Some(temp) = temperature {
            println!("🌡️  温度: {}", temp);
        }
        println!("{}", "=".repeat(60));
    }

    // 2. 初始化消息列表
    let mut messages = vec![Message {
        role: "user".to_string(),
        content: task_content,
        image_url: None,
    }];

    let mut final_output = String::new();

    // 3. 迭代循环
    for iteration in 1..=max_iterations {
        // 显示迭代信息
        print_iteration_header(iteration, max_iterations, verbose);

        // 4. 调用 API
        let response = match chat_request(
            client,
            config,
            &messages,
            model,
            true, // 启用流式输出
            temperature,
        )
        .await
        {
            Ok(resp) => resp,
            Err(e) => {
                eprintln!("\n❌ API 调用失败: {}", e);
                eprintln!("💾 保存当前历史记录以供调试...");
                let _ = history::save_history(&messages, model);
                return Err(e);
            }
        };

        final_output = response.clone();

        // 5. 检查完成标志
        if check_completion(&response, completion_promise) {
            if verbose {
                println!(
                    "\n✅ 任务完成！在第 {} 次迭代中找到完成标志。",
                    iteration
                );
            } else {
                println!("\n✅ 任务完成！({} 次迭代)", iteration);
            }

            // 保存成功的历史记录
            messages.push(Message {
                role: "assistant".to_string(),
                content: response,
                image_url: None,
            });

            if verbose {
                println!("💾 保存历史记录...");
            }
            history::save_history(&messages, model)?;

            return Ok(RalphLoopResult {
                success: true,
                iterations: iteration,
                final_output,
                messages,
            });
        }

        // 6. 未完成，准备下一轮迭代
        if verbose {
            println!("\n⚠️  未找到完成标志，继续迭代...");
        }

        // 7. 添加 AI 响应到历史
        messages.push(Message {
            role: "assistant".to_string(),
            content: response,
            image_url: None,
        });

        // 8. 添加反馈消息
        let feedback = format_feedback(iteration + 1, completion_promise);
        messages.push(Message {
            role: "user".to_string(),
            content: feedback,
            image_url: None,
        });

        // 9. 显示分隔线
        if verbose && iteration < max_iterations {
            println!("\n{}", "-".repeat(60));
        }
    }

    // 10. 达到最大迭代次数
    println!(
        "\n❌ 达到最大迭代次数 ({})，任务未完成。",
        max_iterations
    );

    // 保存失败的历史记录（用于调试）
    if verbose {
        println!("💾 保存历史记录以供调试...");
    }
    history::save_history(&messages, model)?;

    Ok(RalphLoopResult {
        success: false,
        iterations: max_iterations,
        final_output,
        messages,
    })
}

/// 检查响应中是否包含完成标志
fn check_completion(response: &str, promise: &str) -> bool {
    response.contains(promise)
}

/// 格式化反馈消息
fn format_feedback(iteration: usize, promise: &str) -> String {
    format!(
        "上一次尝试未完成任务。这是第 {} 次迭代。\n\
        请继续执行任务，完成所有要求后输出：{}\n\
        提示：检查错误信息，修正问题后重试。",
        iteration, promise
    )
}

/// 打印迭代头部信息
fn print_iteration_header(iteration: usize, max: usize, verbose: bool) {
    if verbose {
        println!("\n🔄 迭代 {}/{}", iteration, max);
        // 使用标准库的时间格式化
        use std::time::SystemTime;
        if let Ok(now) = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH) {
            let secs = now.as_secs();
            let hours = (secs / 3600) % 24;
            let minutes = (secs / 60) % 60;
            let seconds = secs % 60;
            println!("⏰ {:02}:{:02}:{:02}", hours, minutes, seconds);
        }
        println!("{}", "─".repeat(60));
    } else {
        print!("\r🔄 迭代 {}/{}... ", iteration, max);
        let _ = io::stdout().flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_completion() {
        assert!(check_completion("task done COMPLETE", "COMPLETE"));
        assert!(check_completion(
            "多行文本\nCOMPLETE\n其他内容",
            "COMPLETE"
        ));
        assert!(!check_completion("task in progress", "COMPLETE"));
        assert!(!check_completion("", "COMPLETE"));
    }

    #[test]
    fn test_format_feedback() {
        let msg = format_feedback(2, "DONE");
        assert!(msg.contains("第 2 次迭代"));
        assert!(msg.contains("DONE"));
        assert!(msg.contains("继续执行任务"));
    }

    #[test]
    fn test_format_feedback_special_chars() {
        let msg = format_feedback(1, "<promise>COMPLETE</promise>");
        assert!(msg.contains("<promise>COMPLETE</promise>"));
    }
}
