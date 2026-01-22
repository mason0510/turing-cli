//! 图片生成和处理模块
//!
//! 支持功能：
//! - 文本生成图片
//! - 图片上传到 R2
//! - 图片历史记录

use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::Path;
use base64::{Engine as _, engine::general_purpose};
use chrono::Utc;

// ==================== 数据结构 ====================

/// 图片生成结果
#[derive(Debug, Clone)]
pub struct ImageResult {
    pub url: String,
    pub source: String,
    pub gen_time: f64,
    pub upload_time: f64,
}

/// 图片历史记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageHistoryEntry {
    pub timestamp: String,
    pub prompt: String,
    pub url: String,
    pub model: String,
    pub source: String,
    pub gen_time: f64,
    pub upload_time: f64,
}

// ==================== 图片生成（YUNWU API） ====================

/// 使用 YUNWU Chat API 生成图片
pub async fn generate_image_yunwu(
    prompt: &str,
    model: &str,
) -> Result<(Vec<u8>, String), String> {
    use std::time::Instant;

    let start = Instant::now();

    // 获取环境变量
    let url = env::var("YUNWU_IMAGE_URL")
        .map_err(|_| "[YUNWU] 未配置 YUNWU_IMAGE_URL".to_string())?;
    let key = env::var("YUNWU_IMAGE_KEY")
        .map_err(|_| "[YUNWU] 未配置 YUNWU_IMAGE_KEY".to_string())?;

    // 构建请求
    let client = reqwest::Client::new();
    let payload = serde_json::json!({
        "model": model,
        "messages": [{
            "role": "user",
            "content": prompt
        }],
        "max_tokens": 4096
    });

    let response = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", key))
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("[YUNWU请求失败] {}", e))?;

    let status = response.status();
    let response_text = response.text().await
        .map_err(|e| format!("[YUNWU响应读取失败] {}", e))?;

    if !status.is_success() {
        return Err(format!("[YUNWU HTTP {}] {}", status.as_u16(), &response_text[..200.min(response_text.len())]));
    }

    // 解析响应
    let result: serde_json::Value = serde_json::from_str(&response_text)
        .map_err(|e| format!("[YUNWU JSON解析失败] {}", e))?;

    // 提取图片数据
    if let Some(choices) = result.get("choices").and_then(|c| c.as_array()) {
        if !choices.is_empty() {
            if let Some(msg) = choices[0].get("message").and_then(|m| m.get("content")) {
                let content = msg.as_str().unwrap_or("");

                // 格式1: base64 图片数据
                if let Some(base64_data) = extract_base64_image(content) {
                    let gen_time = start.elapsed().as_secs_f64();
                    return Ok((base64_data, format!("YUNWU ({:.1}s)", gen_time)));
                }

                // 格式2: Markdown 图片URL
                if let Some(img_url) = extract_markdown_image_url(content) {
                    let image_data = download_image(&img_url).await?;
                    let gen_time = start.elapsed().as_secs_f64();
                    return Ok((image_data, format!("YUNWU ({:.1}s)", gen_time)));
                }

                // 格式3: 直接URL
                if let Some(img_url) = extract_direct_image_url(content) {
                    let image_data = download_image(&img_url).await?;
                    let gen_time = start.elapsed().as_secs_f64();
                    return Ok((image_data, format!("YUNWU ({:.1}s)", gen_time)));
                }
            }
        }
    }

    Err(format!("[YUNWU响应异常] {}", &response_text[..200.min(response_text.len())]))
}

/// 提取 base64 图片数据
fn extract_base64_image(content: &str) -> Option<Vec<u8>> {
    use regex::Regex;
    let re = Regex::new(r"data:image/[^;]+;base64,([A-Za-z0-9+/=]+)").ok()?;
    re.captures(content)?.get(1).map(|m| {
        general_purpose::STANDARD.decode(m.as_str()).ok()
    }).flatten()
}

/// 提取 Markdown 格式的图片 URL
fn extract_markdown_image_url(content: &str) -> Option<String> {
    use regex::Regex;
    let re = Regex::new(r"!\[image\]\((https?://[^\)]+)\)").ok()?;
    re.captures(content)?.get(1).map(|m| m.as_str().to_string())
}

/// 提取直接的图片 URL
fn extract_direct_image_url(content: &str) -> Option<String> {
    use regex::Regex;
    let re = Regex::new(r"(https?://[^\s]+\.(?:png|jpg|jpeg|webp))").ok()?;
    re.captures(content)?.get(1).map(|m| m.as_str().to_string())
}

/// 下载图片
async fn download_image(url: &str) -> Result<Vec<u8>, String> {
    let response = reqwest::get(url)
        .await
        .map_err(|e| format!("[图片下载失败] {}", e))?;

    if !response.status().is_success() {
        return Err(format!("[图片下载 HTTP {}]", response.status().as_u16()));
    }

    response.bytes()
        .await
        .map(|b| b.to_vec())
        .map_err(|e| format!("[图片数据读取失败] {}", e))
}

// ==================== 图片生成（ZYAI API） ====================

/// 使用 ZYAI (Gemini Native API) 生成图片
pub async fn generate_image_zyai(
    prompt: &str,
    model: &str,
) -> Result<(Vec<u8>, String), String> {
    use std::time::Instant;

    let start = Instant::now();

    // 获取环境变量
    let url_template = env::var("ZYAI_IMAGE_URL")
        .map_err(|_| "[ZYAI] 未配置 ZYAI_IMAGE_URL".to_string())?;
    let key = env::var("ZYAI_IMAGE_KEY")
        .map_err(|_| "[ZYAI] 未配置 ZYAI_IMAGE_KEY".to_string())?;

    // 替换模型名
    let url = url_template.replace("{model}", model);

    // 构建请求（Gemini Native API格式）
    let client = reqwest::Client::new();
    let payload = serde_json::json!({
        "contents": [{
            "parts": [{"text": prompt}]
        }],
        "generationConfig": {
            "responseModalities": ["TEXT", "IMAGE"]
        }
    });

    let response = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", key))
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("[ZYAI] 请求失败: {}", e))?;

    let status = response.status();
    if !status.is_success() {
        let error_body = response.text().await.unwrap_or_default();
        return Err(format!("[ZYAI HTTP {}] {}", status.as_u16(), &error_body[..error_body.len().min(200)]));
    }

    let result: serde_json::Value = response.json().await
        .map_err(|e| format!("[ZYAI] 响应解析失败: {}", e))?;

    // 提取图片数据（Gemini Native API响应格式）
    if let Some(candidates) = result.get("candidates").and_then(|v| v.as_array()) {
        for candidate in candidates {
            if let Some(parts) = candidate.get("content")
                .and_then(|c| c.get("parts"))
                .and_then(|p| p.as_array())
            {
                for part in parts {
                    if let Some(inline_data) = part.get("inlineData") {
                        if let Some(data_str) = inline_data.get("data").and_then(|d| d.as_str()) {
                            let image_data = general_purpose::STANDARD.decode(data_str)
                                .map_err(|e| format!("[ZYAI] Base64解码失败: {}", e))?;
                            return Ok((image_data, "ZYAI".to_string()));
                        }
                    }
                }
            }
        }
    }

    Err(format!("[ZYAI响应异常] {}", serde_json::to_string(&result).unwrap_or_default()[..200.min(result.to_string().len())].to_string()))
}

// ==================== R2 上传 ====================

/// 上传图片到 R2
pub async fn upload_to_r2(image_data: &[u8], filename: &str) -> Result<String, String> {
    use s3::{bucket::Bucket, creds::Credentials};

    // 获取 R2 配置
    let endpoint = env::var("R2_ENDPOINT")
        .map_err(|_| "[R2] 未配置 R2_ENDPOINT".to_string())?;
    let bucket_name = env::var("R2_BUCKET")
        .map_err(|_| "[R2] 未配置 R2_BUCKET".to_string())?;
    let access_key = env::var("R2_ACCESS_KEY_ID")
        .map_err(|_| "[R2] 未配置 R2_ACCESS_KEY_ID".to_string())?;
    let secret_key = env::var("R2_SECRET_ACCESS_KEY")
        .map_err(|_| "[R2] 未配置 R2_SECRET_ACCESS_KEY".to_string())?;
    let public_url = env::var("R2_PUBLIC_URL")
        .map_err(|_| "[R2] 未配置 R2_PUBLIC_URL".to_string())?;

    // 构建对象键
    let key = format!("nexusai/img/{}", filename);

    // 创建 S3 凭证
    let credentials = Credentials::new(
        Some(&access_key),
        Some(&secret_key),
        None,
        None,
        None,
    )
    .map_err(|e| format!("[R2凭证失败] {}", e))?;

    // 创建 Bucket 实例（R2 兼容 S3 协议）
    let region = s3::Region::Custom {
        region: "auto".to_string(),
        endpoint: endpoint.trim_end_matches('/').to_string(),
    };

    let bucket = Bucket::new(&bucket_name, region.clone(), credentials)
        .map_err(|e| format!("[R2初始化失败] {}", e))?;

    // 上传文件
    let _response_data = bucket
        .put_object_with_content_type(
            &key,
            image_data,
            "image/png",
        )
        .await
        .map_err(|e| format!("[R2上传失败] {}", e))?;
    let final_url = format!("{}/{}", public_url.trim_end_matches('/'), key);

    Ok(final_url)
}

// ==================== 图片历史记录 ====================

const HISTORY_FILE: &str = "~/.gchat_image_history.json";

/// 保存图片历史记录
pub fn save_image_history(entry: &ImageHistoryEntry) -> Result<(), String> {
    let history_path = Path::new(HISTORY_FILE).expand_env();

    // 读取现有历史
    let mut history: Vec<ImageHistoryEntry> = if history_path.exists() {
        let content = fs::read_to_string(&history_path)
            .map_err(|e| format!("读取历史文件失败: {}", e))?;
        serde_json::from_str(&content)
            .unwrap_or_default()
    } else {
        vec![]
    };

    // 添加新记录（保留最近 100 条）
    history.push(entry.clone());
    if history.len() > 100 {
        history = history.into_iter().rev().take(100).collect();
    }

    // 保存
    let json = serde_json::to_string_pretty(&history)
        .map_err(|e| format!("序列化历史失败: {}", e))?;

    // 确保父目录存在
    if let Some(parent) = history_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("创建历史目录失败: {}", e))?;
    }

    fs::write(&history_path, json)
        .map_err(|e| format!("写入历史文件失败: {}", e))?;

    Ok(())
}

/// 查询图片历史
pub fn query_image_history(search: Option<&str>) -> Vec<ImageHistoryEntry> {
    let history_path = Path::new(HISTORY_FILE).expand_env();

    if !history_path.exists() {
        return vec![];
    }

    let content = fs::read_to_string(&history_path).unwrap_or_default();
    let mut history: Vec<ImageHistoryEntry> = serde_json::from_str(&content).unwrap_or_default();

    // 按时间倒序
    history.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

    // 搜索过滤
    if let Some(keyword) = search {
        let keyword_lower = keyword.to_lowercase();
        history = history.into_iter()
            .filter(|entry| {
                entry.prompt.to_lowercase().contains(&keyword_lower)
                    || entry.source.to_lowercase().contains(&keyword_lower)
            })
            .collect();
    }

    history
}

// ==================== 辅助函数 ====================

/// 生成文件名
pub fn generate_filename() -> String {
    format!("gchat_{}.png",
        Utc::now().format("%Y%m%d_%H%M%S")
    )
}

/// 展开环境变量（如 ~）
trait ExpandEnv {
    fn expand_env(&self) -> std::path::PathBuf;
}

impl ExpandEnv for std::path::Path {
    fn expand_env(&self) -> std::path::PathBuf {
        let path_str = self.to_str().unwrap_or("");
        if path_str.starts_with("~/") {
            if let Some(home) = env::var("HOME").ok() {
                return std::path::PathBuf::from(format!("{}/{}", home, &path_str[2..]));
            }
        }
        self.to_path_buf()
    }
}
