use std::env;

pub struct Config {
    pub base_url: String,
    pub key: Option<String>,
    pub command_name: String,
}

impl Config {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        // 获取命令名称（gchat 或 turing）
        let command_name = env::current_exe()?
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("gchat")
            .to_string();

        let upper_name = command_name.to_uppercase();

        // 优先使用命令特定的环境变量，否则回退到 GCHAT_*
        let base_url = env::var(format!("{}_BASE_URL", upper_name))
            .or_else(|_| env::var("GCHAT_BASE_URL"))?;

        let key = env::var(format!("{}_KEY", upper_name))
            .ok()
            .filter(|k| !k.is_empty())
            .or_else(|| env::var("GCHAT_KEY").ok().filter(|k| !k.is_empty()));

        Ok(Self { base_url, key, command_name })
    }
}

pub fn resolve_model(model: &str) -> String {
    match model {
        // flash 系列：所有映射到 gemini-2.5-pro（flash 模型不可用）
        "flash" | "flash2" | "flash3" => "gemini-2.5-pro".to_string(),
        // pro 系列
        "pro" => "gemini-2.5-pro".to_string(),
        "pro3" => "gemini-3-pro-preview".to_string(), // Gemini 3.0 preview 可用
        // 直接传入模型名
        _ => model.to_string(),
    }
}
