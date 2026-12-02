use crate::{ModelPricing, ProviderPricing, TokenPrices};

pub const BEDROCK: ProviderPricing = ProviderPricing {
	name: "bedrock",
	models: BEDROCK_MODELS,
};

const BEDROCK_MODELS: &[ModelPricing] = &[
	ModelPricing {
		name: "global.amazon.ergo-1.0",
		prices: TokenPrices {
			input_normal: 1.0,
			input_cached: Some(0.03),
			input_cache_write: Some(1.25),
			output_normal: 3.0,
			output_reasoning: None,
		},
		tiers: &[],
	},
	ModelPricing {
		name: "us.amazon.ergo-1.0",
		prices: TokenPrices {
			input_normal: 1.1,
			input_cached: Some(0.033),
			input_cache_write: Some(1.375),
			output_normal: 3.3,
			output_reasoning: None,
		},
		tiers: &[],
	},
	ModelPricing {
		name: "us.amazon.nova-2-lite",
		prices: TokenPrices {
			input_normal: 0.3,
			input_cached: Some(0.075),
			input_cache_write: None,
			output_normal: 2.5,
			output_reasoning: None,
		},
		tiers: &[],
	},
	ModelPricing {
		name: "us.amazon.nova-2-omni",
		prices: TokenPrices {
			input_normal: 0.3,
			input_cached: Some(0.075),
			input_cache_write: None,
			output_normal: 2.5,
			output_reasoning: None,
		},
		tiers: &[],
	},
	ModelPricing {
		name: "us.amazon.nova-2-pro",
		prices: TokenPrices {
			input_normal: 1.25,
			input_cached: Some(0.3125),
			input_cache_write: None,
			output_normal: 10.0,
			output_reasoning: None,
		},
		tiers: &[],
	},
	ModelPricing {
		name: "us.amazon.titan-text-embeddings-v2",
		prices: TokenPrices {
			input_normal: 0.02,
			input_cached: None,
			input_cache_write: None,
			output_normal: 0.0,
			output_reasoning: None,
		},
		tiers: &[],
	},
];
