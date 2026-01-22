use clap::Parser;
use crate::models::WorkMode;

#[derive(Debug, Clone, Parser)]
#[command(name = "gchat")]
#[command(about = "Rust GChat - 快速、安全、优美的命令行 AI 工具", long_about = None)]
#[command(version)]
pub struct Cli {
    /// 模型名称 (flash, flash2, flash3, pro, pro3)
    #[arg(short = 'm', long = "model", default_value = "pro")]
    pub model: String,

    /// 单次提示模式
    #[arg(short = 'p', long = "prompt")]
    pub prompt: Option<String>,

    /// 继续上一次会话
    #[arg(short = 'c', long = "continue")]
    pub continue_session: bool,

    /// JSON 格式输出
    #[arg(long = "json")]
    pub output_json: bool,

    /// 禁用流式输出
    #[arg(long = "no-stream")]
    pub no_stream: bool,

    /// 安静模式
    #[arg(short = 'q', long = "quiet")]
    pub quiet: bool,

    /// 列出可用模型
    #[arg(long = "list-models")]
    pub list_models: bool,

    /// 工作模式 (plan/code)
    #[arg(short = 'M', long = "mode", default_value = "code")]
    pub mode: String,

    /// 提示词（位置参数，支持多行文本）
    #[arg(value_name = "PROMPT", num_args = 0..)]
    pub positional_prompt: Option<Vec<String>>,

    // === Ralph Loop 模式参数 ===
    /// 启用 Ralph Loop 模式 - 自动迭代直到任务完成
    #[arg(long = "ralph-loop")]
    pub ralph_loop: bool,

    /// 任务描述文件路径
    #[arg(long = "task-file", default_value = "PROMPT.md")]
    pub task_file: String,

    /// 完成标志（任务完成时输出的字符串）
    #[arg(long = "completion-promise", default_value = "COMPLETE")]
    pub completion_promise: String,

    /// 最大迭代次数
    #[arg(long = "max-iterations", default_value = "50")]
    pub max_iterations: usize,

    /// 显示详细迭代日志
    #[arg(long = "verbose-loop")]
    pub verbose_loop: bool,

    // === 前置条件检查参数 ===
    /// 启用前置条件检查 - AI 分析并检查任务所需条件
    #[arg(long = "check-prereq")]
    pub check_prereq: bool,

    // === 图片功能参数 ===
    /// 生成图片 (支持免引号: gchat -d a cute cat)
    #[arg(short = 'd', long = "draw", value_name = "WORD", num_args = 0..)]
    pub draw: Option<Vec<String>>,

    /// 图片生成模型 (gemini-3-pro-image-preview, gemini-3-pro-image-preview-4k)
    #[arg(long = "image-model", default_value = "gemini-3-pro-image-preview")]
    pub image_model: String,

    /// 参考图片路径 (垫图，最多3张)
    #[arg(short = 'r', long = "ref", value_name = "IMAGE_PATH", num_args = 1..=3)]
    pub ref_images: Option<Vec<String>>,

    /// 获取图片的JSON描述 (用于精准修图)
    #[arg(short = 'D', long = "describe", value_name = "IMAGE_PATH")]
    pub describe_image: Option<String>,

    /// 根据JSON描述生成新图片 (JSON精准修图)
    #[arg(short = 'E', long = "edit-json", value_name = "JSON_FILE")]
    pub edit_json: Option<String>,

    /// 使用风格 (无参数=列出所有风格, 指定ID=查看详情)
    #[arg(short = 'S', long = "style", value_name = "STYLE_ID", num_args = 0..=1)]
    pub style: Option<Vec<String>>,

    /// 查看图片历史 (可选搜索关键词)
    #[arg(short = 'H', long = "image-history", value_name = "SEARCH", num_args = 0..=1)]
    pub image_history: Option<Vec<String>>,

    /// 历史记录显示数量限制
    #[arg(long = "history-limit", default_value = "20")]
    pub history_limit: usize,
}

impl Cli {
    pub fn work_mode(&self) -> WorkMode {
        match self.mode.to_lowercase().as_str() {
            "plan" => WorkMode::Plan,
            _ => WorkMode::Code,
        }
    }
}
