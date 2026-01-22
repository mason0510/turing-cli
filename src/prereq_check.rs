use crate::api::chat_request;
use crate::config::Config;
use crate::models::Message;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::process::Command;

/// 前置条件类型
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "lowercase")]
pub enum PrereqType {
    #[serde(rename = "env")]
    EnvVar,      // 环境变量
    #[serde(rename = "file")]
    File,        // 文件/目录
    #[serde(rename = "command")]
    Command,     // 命令可用性
    #[serde(rename = "network")]
    Network,     // 网络连接
}

/// 前置条件定义
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Prerequisite {
    #[serde(rename = "type")]
    pub prereq_type: PrereqType,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,  // 环境变量的期望值（可选）
    pub reason: String,
}

/// AI 返回的前置条件列表
#[derive(Debug, Serialize, Deserialize)]
pub struct PrereqResponse {
    pub prerequisites: Vec<Prerequisite>,
}

/// 检查结果
#[derive(Debug)]
pub struct CheckResult {
    pub prereq: Prerequisite,
    pub satisfied: bool,
    pub message: String,
}

/// 使用 AI 分析任务，提取前置条件
pub async fn analyze_prerequisites(
    client: &Client,
    config: &Config,
    task: &str,
    model: &str,
    temperature: Option<f32>,
) -> Result<Vec<Prerequisite>, Box<dyn std::error::Error>> {
    let prompt = format!(
        r#"分析以下任务需要的前置条件，以 JSON 格式返回。

任务：{}

请分析执行此任务需要满足的条件，包括：
- 环境变量（API Key、配置等）
- 文件/目录（是否存在）
- 命令工具（git、docker、npm 等）
- 网络连接（API 端点是否可达）

返回格式：
{{
  "prerequisites": [
    {{
      "type": "env",
      "name": "TURING_KEY",
      "reason": "调用 AI API 需要认证"
    }},
    {{
      "type": "file",
      "name": "/path/to/config.json",
      "reason": "读取项目配置"
    }},
    {{
      "type": "command",
      "name": "docker",
      "reason": "需要启动容器"
    }},
    {{
      "type": "network",
      "name": "https://api.example.com",
      "reason": "需要访问外部 API"
    }}
  ]
}}

**重要**：只返回 JSON，不要额外解释。如果任务不需要任何前置条件，返回空数组。"#,
        task
    );

    let messages = vec![Message {
        role: "user".to_string(),
        content: prompt,
        image_url: None,
    }];

    let response = chat_request(client, config, &messages, model, false, temperature).await?;

    // 提取 JSON（去除可能的 markdown 代码块标记）
    let mut json_str = response
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim()
        .to_string();

    // 修复 AI 可能错误转义的字符（如 DATABASE\_URL）
    json_str = json_str.replace("\\_", "_");
    json_str = json_str.replace("\\-", "-");

    let prereq_response: PrereqResponse = serde_json::from_str(&json_str)
        .map_err(|e| format!("AI 返回的 JSON 格式错误: {}\n原始响应: {}", e, json_str))?;

    Ok(prereq_response.prerequisites)
}

/// 检查单个前置条件
pub fn check_prerequisite(prereq: &Prerequisite) -> CheckResult {
    match prereq.prereq_type {
        PrereqType::EnvVar => check_env_var(prereq),
        PrereqType::File => check_file(prereq),
        PrereqType::Command => check_command(prereq),
        PrereqType::Network => check_network(prereq),
    }
}

/// 检查环境变量
fn check_env_var(prereq: &Prerequisite) -> CheckResult {
    match std::env::var(&prereq.name) {
        Ok(value) => {
            // 如果指定了期望值，检查是否匹配
            if let Some(expected) = &prereq.value {
                if &value == expected {
                    CheckResult {
                        prereq: prereq.clone(),
                        satisfied: true,
                        message: format!("环境变量 {} = {} ✓", prereq.name, value),
                    }
                } else {
                    CheckResult {
                        prereq: prereq.clone(),
                        satisfied: false,
                        message: format!(
                            "环境变量 {} 的值不符合预期\n  期望: {}\n  实际: {}",
                            prereq.name, expected, value
                        ),
                    }
                }
            } else {
                CheckResult {
                    prereq: prereq.clone(),
                    satisfied: true,
                    message: format!("环境变量 {} 已设置 ✓", prereq.name),
                }
            }
        }
        Err(_) => CheckResult {
            prereq: prereq.clone(),
            satisfied: false,
            message: format!("环境变量 {} 未设置\n  原因: {}", prereq.name, prereq.reason),
        },
    }
}

/// 检查文件/目录
fn check_file(prereq: &Prerequisite) -> CheckResult {
    let path = std::path::Path::new(&prereq.name);
    if path.exists() {
        CheckResult {
            prereq: prereq.clone(),
            satisfied: true,
            message: format!("文件/目录 {} 存在 ✓", prereq.name),
        }
    } else {
        CheckResult {
            prereq: prereq.clone(),
            satisfied: false,
            message: format!("文件/目录 {} 不存在\n  原因: {}", prereq.name, prereq.reason),
        }
    }
}

/// 检查命令是否可用
fn check_command(prereq: &Prerequisite) -> CheckResult {
    let result = Command::new("which")
        .arg(&prereq.name)
        .output();

    match result {
        Ok(output) if output.status.success() => CheckResult {
            prereq: prereq.clone(),
            satisfied: true,
            message: format!("命令 {} 可用 ✓", prereq.name),
        },
        _ => CheckResult {
            prereq: prereq.clone(),
            satisfied: false,
            message: format!(
                "命令 {} 不可用（未安装或不在 PATH 中）\n  原因: {}",
                prereq.name, prereq.reason
            ),
        },
    }
}

/// 检查网络连接（简单 ping）
fn check_network(prereq: &Prerequisite) -> CheckResult {
    // 简单实现：尝试解析 URL
    if prereq.name.starts_with("http://") || prereq.name.starts_with("https://") {
        // TODO: 可以用 reqwest 做实际的 HEAD 请求
        CheckResult {
            prereq: prereq.clone(),
            satisfied: true,
            message: format!("网络端点 {} 格式正确 ✓", prereq.name),
        }
    } else {
        CheckResult {
            prereq: prereq.clone(),
            satisfied: false,
            message: format!("网络端点 {} 格式错误（需要 http:// 或 https://）", prereq.name),
        }
    }
}

/// 判断任务是否需要前置条件检查（是否为工程任务）
async fn is_engineering_task(
    client: &Client,
    config: &Config,
    task: &str,
    model: &str,
    temperature: Option<f32>,
) -> Result<bool, Box<dyn std::error::Error>> {
    let prompt = format!(
        r#"判断以下任务是否为工程类任务（开发、部署、构建、运维等需要环境和工具的任务）。

任务：{}

工程类任务示例：
- 部署应用到服务器
- 构建 Docker 镜像
- 运行测试套件
- 生成图片/视频
- 调用外部 API
- 数据库操作

非工程类任务示例：
- 解释代码原理
- 回答技术问题
- 分析文本内容
- 提供建议

请只返回 YES 或 NO，不要额外解释。"#,
        task
    );

    let messages = vec![Message {
        role: "user".to_string(),
        content: prompt,
        image_url: None,
    }];

    let response = chat_request(client, config, &messages, model, false, temperature).await?;

    Ok(response.trim().to_uppercase().contains("YES"))
}

/// 执行完整的前置条件检查流程
pub async fn run_prereq_check(
    client: &Client,
    config: &Config,
    task: &str,
    model: &str,
    temperature: Option<f32>,
    verbose: bool,
) -> Result<bool, Box<dyn std::error::Error>> {
    println!("🔍 分析任务类型...\n");

    // 0. 判断是否为工程任务
    let is_engineering = is_engineering_task(client, config, task, model, temperature).await?;

    if !is_engineering {
        println!("✅ 此任务为普通对话，无需前置条件检查\n");
        return Ok(true);
    }

    println!("📋 检测到工程类任务，开始检查前置条件...\n");

    // 1. AI 分析前置条件
    let prerequisites = analyze_prerequisites(client, config, task, model, temperature).await?;

    if prerequisites.is_empty() {
        println!("✅ 此任务不需要特殊的前置条件\n");
        return Ok(true);
    }

    println!("📋 检测到 {} 个前置条件：\n", prerequisites.len());

    // 2. 逐项检查
    let mut results = Vec::new();
    for (i, prereq) in prerequisites.iter().enumerate() {
        if verbose {
            println!("  [{}] 检查: {} - {}", i + 1, prereq.name, prereq.reason);
        }

        let result = check_prerequisite(prereq);
        results.push(result);
    }

    // 3. 输出结果
    println!("\n{}", "=".repeat(60));
    println!("检查结果：\n");

    let mut all_satisfied = true;
    let mut satisfied_count = 0;

    for result in &results {
        let icon = if result.satisfied { "✅" } else { "❌" };
        println!("{} {}", icon, result.message);

        if result.satisfied {
            satisfied_count += 1;
        } else {
            all_satisfied = false;
        }
    }

    println!("\n{}", "=".repeat(60));
    println!(
        "总结: {}/{} 条件满足\n",
        satisfied_count,
        results.len()
    );

    if all_satisfied {
        println!("✅ 所有前置条件已满足，可以执行任务！\n");
        Ok(true)
    } else {
        println!("❌ 前置条件不满足，拒绝执行任务！");
        println!("请先解决上述问题后再重试。\n");
        Ok(false)
    }
}
