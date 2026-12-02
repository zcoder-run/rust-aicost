mod data_anthropic;
mod data_deepseek;
mod data_fireworks;
mod data_gemini;
mod data_groq;
mod data_kimi;
mod data_mimo;
mod data_minimax;
mod data_openai;
mod data_qwen_cloud;
mod data_together;
mod data_xai;
mod data_zai;

// for cost to peek on model names
pub mod data_bedrock;

use crate::ProviderPricing;

pub const PROVIDERS: &[ProviderPricing] = &[
	data_openai::OPENAI,
	data_groq::GROQ,
	data_gemini::GEMINI,
	data_bedrock::BEDROCK,
	data_deepseek::DEEPSEEK,
	data_anthropic::ANTHROPIC,
	data_xai::XAI,
	data_qwen_cloud::QWEN_CLOUD,
	data_fireworks::FIREWORKS,
	data_together::TOGETHER,
	data_zai::ZAI,
	data_mimo::MIMO,
	data_minimax::MINIMAX,
	data_kimi::KIMI,
];
