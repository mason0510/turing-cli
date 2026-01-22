mod api;
mod cli;
mod config;
mod history;
mod image;
mod interactive;
mod models;
mod prereq_check;
mod ralph_loop;

use api::chat_request;
use clap::Parser;
use cli::Cli;
use config::{Config, resolve_model};
use image::{
    save_image_history,
    query_image_history, ImageHistoryEntry,
    generate_image_yunwu, generate_image_zyai, upload_to_r2, generate_filename,
};
use interactive::interactive_mode;
use models::{JsonOutput, validate_thinking_trajectory};
use prereq_check::run_prereq_check;
use ralph_loop::run_ralph_loop;
use reqwest::Client;
use chrono::Utc;

/// 智能合并位置参数为完整提示词
fn merge_positional_args(args: &Option<Vec<String>>) -> Option<String> {
    match args {
        None => None,
        Some(vec) if vec.is_empty() => None,
        Some(vec) => {
            // 智能判断：如果只有一个参数，直接返回
            // 如果有多个参数，用换行符连接（保持原格式）
            let merged = if vec.len() == 1 {
                vec[0].clone()
            } else {
                vec.join("\n")
            };
            Some(merged)
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let config = Config::from_env()?;
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()?;

    // === 图片功能路由 ===

    // 1. 生成图片
    if cli.draw.is_some() {
        let prompt_words = cli.draw.unwrap_or_default();
        let prompt = if prompt_words.is_empty() {
            return Err("请提供图片生成提示词".into());
        } else {
            prompt_words.join(" ")
        };

        println!("🎨 生成图片: {}", prompt);

        // 调用图片生成 API（YUNWU -> ZYAI 降级）
        let start = std::time::Instant::now();
        let model = &cli.image_model;

        let (image_data, source) = match generate_image_yunwu(&prompt, model).await {
            Ok(result) => result,
            Err(yunwu_error) => {
                eprintln!("⚠️  YUNWU 失败: {}", yunwu_error);
                eprintln!("📡 尝试 ZYAI 后端...");
                match generate_image_zyai(&prompt, model).await {
                    Ok(result) => result,
                    Err(zyai_error) => {
                        eprintln!("❌ ZYAI 失败: {}", zyai_error);
                        return Err(format!("所有后端失败:\n- YUNWU: {}\n- ZYAI: {}", yunwu_error, zyai_error).into());
                    }
                }
            }
        };

        let gen_time = start.elapsed().as_secs_f64();

        // 上传到 R2
        let filename = generate_filename();
        let upload_start = std::time::Instant::now();

        match upload_to_r2(&image_data, &filename).await {
            Ok(url) => {
                let upload_time = upload_start.elapsed().as_secs_f64();
                let total_time = gen_time + upload_time;

                println!("{}", url);
                println!("[{}] {:.1}s生成 + {:.1}s上传 = {:.1}s",
                    source, gen_time, upload_time, total_time);

                // 保存历史记录
                let entry = ImageHistoryEntry {
                    timestamp: Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                    prompt: prompt.clone(),
                    url: url.clone(),
                    model: model.clone(),
                    source: source.clone(),
                    gen_time,
                    upload_time,
                };

                if let Err(e) = save_image_history(&entry) {
                    eprintln!("警告: 保存历史失败: {}", e);
                }

                return Ok(());
            }
            Err(e) => {
                return Err(format!("R2 上传失败: {}", e).into());
            }
        }
    }

    // 2. 获取图片描述
    if let Some(ref image_path) = cli.describe_image {
        println!("📸 分析图片: {}", image_path);

        // TODO: 调用图片描述 API
        return Err("图片描述功能开发中...".into());
    }

    // 3. JSON 修图
    if let Some(ref json_path) = cli.edit_json {
        println!("🖼️  JSON 修图: {}", json_path);

        // TODO: 调用 JSON 修图 API
        return Err("JSON 修图功能开发中...".into());
    }

    // 4. 查看风格
    if cli.style.is_some() {
        let _style_args = cli.style.unwrap();
        // TODO: 实现风格列表
        println!("🎨 风格功能开发中...");
        return Ok(());
    }

    // 5. 查看图片历史
    if cli.image_history.is_some() {
        let history_args = cli.image_history.unwrap();
        let search = if history_args.is_empty() {
            None
        } else {
            Some(history_args[0].as_str())
        };

        println!("📚 图片历史:");
        if let Some(keyword) = search {
            println!("搜索关键词: {}", keyword);
        }

        // 查询并显示历史记录
        let history = query_image_history(search);
        if history.is_empty() {
            println!("  (暂无记录)");
        } else {
            for entry in history.iter().take(cli.history_limit) {
                println!("[生成] {} | {} ({:.1}s)",
                    entry.timestamp,
                    entry.source,
                    entry.gen_time + entry.upload_time
                );
                println!("       {}", entry.prompt);
                println!("       → {}", entry.url);
                println!();
            }
        }

        return Ok(());
    }

    // === 原有功能 ===

    // 列出模型
    if cli.list_models {
        println!("可用模型:");
        println!("  flash   -> gemini-3-flash-preview (最新 3.0 Flash) ⭐ 推荐");
        println!("  flash3  -> gemini-3-flash-preview (同上)");
        println!("  flash2  -> gemini-2.5-flash (旧版 Flash)");
        println!("  pro     -> gemini-2.5-pro (Pro)");
        println!("  pro3    -> gemini-3.0-pro (3.0 Pro)");
        println!();
        println!("工作模式:");
        println!("  code    -> 代码模式 (temp=0.0, 可写文件)");
        println!("  plan    -> 规划模式 (temp=0.3, 只读)");
        println!();
        println!("当前配置 ({}):", config.command_name.to_uppercase());
        println!("  BASE_URL: {}", config.base_url);
        println!("  KEY: {}", if config.key.is_some() { "已设置" } else { "未设置" });
        println!();
        println!("配置方式:");
        println!("  export {}_BASE_URL='https://...'", config.command_name.to_uppercase());
        println!("  export {}_KEY='sk-...'", config.command_name.to_uppercase());
        return Ok(());
    }

    // 前置条件检查
    if cli.check_prereq {
        let model = resolve_model(&cli.model);
        let work_mode = cli.work_mode();

        // 获取任务描述
        let task = if cli.ralph_loop {
            // Ralph Loop 模式：从任务文件读取
            std::fs::read_to_string(&cli.task_file)
                .map_err(|e| format!("无法读取任务文件 {}: {}", cli.task_file, e))?
        } else {
            // 单次提示模式
            cli.prompt
                .clone()
                .or_else(|| merge_positional_args(&cli.positional_prompt))
                .ok_or("前置条件检查需要提供任务描述（使用 -p 或位置参数）")?
        };

        let all_satisfied = run_prereq_check(
            &client,
            &config,
            &task,
            &model,
            Some(work_mode.temperature()),
            cli.verbose_loop,
        )
        .await?;

        if !all_satisfied {
            eprintln!("❌ 前置条件检查失败，拒绝执行任务");
            std::process::exit(1);
        }

        // 如果只是检查，不执行后续任务，则在此返回
        if !cli.ralph_loop && cli.prompt.is_none() && merge_positional_args(&cli.positional_prompt).is_none() {
            println!("✅ 前置条件检查完成");
            return Ok(());
        }
    }

    // Ralph Loop 模式
    if cli.ralph_loop {
        let model = resolve_model(&cli.model);
        let work_mode = cli.work_mode();

        if !cli.quiet {
            println!("🔁 Ralph Loop 模式");
            println!("📋 工作模式: {} (temp={})", work_mode.name(), work_mode.temperature());
        }

        let result = run_ralph_loop(
            &client,
            &config,
            &cli.task_file,
            &cli.completion_promise,
            cli.max_iterations,
            &model,
            Some(work_mode.temperature()),
            cli.verbose_loop,
        )
        .await?;

        // 根据执行结果设置退出码
        if !result.success {
            std::process::exit(1);
        }

        return Ok(());
    }

    // 判断模式
    let has_prompt = cli.prompt.is_some() || merge_positional_args(&cli.positional_prompt).is_some();

    // 显示工作模式
    let work_mode = cli.work_mode();
    if !cli.quiet {
        println!("📋 工作模式: {} (temp={})",
            work_mode.name(),
            work_mode.temperature()
        );
    }

    if !has_prompt {
        // 交互模式
        let model = resolve_model(&cli.model);
        interactive_mode(&client, &config, &model, cli.continue_session, Some(work_mode.temperature())).await?;
    } else {
        // 单次提示模式
        let positional = merge_positional_args(&cli.positional_prompt);
        let prompt = cli.prompt.as_ref()
            .or_else(|| positional.as_ref())
            .ok_or("缺少提示词")?;

        let model = resolve_model(&cli.model);
        let use_stream = !cli.no_stream && !cli.output_json;

        let mut messages = vec![crate::models::Message {
            role: "user".to_string(),
            content: prompt.clone(),
            image_url: None,
        }];

        // Phase 1: Thinking 规则验证
        if let Err(e) = validate_thinking_trajectory(&mut messages) {
            eprintln!("⚠️  Thinking 验证失败: {}", e);
        }

        // Phase 1: 使用工作模式的 temperature
        let response = chat_request(&client, &config, &messages, &model, use_stream, Some(work_mode.temperature())).await?;

        if cli.output_json {
            let output = JsonOutput {
                model: cli.model.clone(),
                backend: config.command_name.clone(),
                prompt: prompt.clone(),
                response: response.clone(),
                success: true,
            };
            println!("{}", serde_json::to_string_pretty(&output)?);
        } else if !response.is_empty() {
            // 非流式模式：直接输出回复
            println!("{}", response);
        }
        // 流式模式下 response 为空（内容已在 api.rs 实时打印）
    }

    Ok(())
}
