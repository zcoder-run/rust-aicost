use super::cost_bedrock::bedrock_pricing_target;
use super::*;
use crate::{PricingTier, TokenPrices};
use genai::chat::{PromptTokensDetails, Usage};

type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

#[test]
fn test_pricing_core_cost_simple() -> TestResult {
	// -- Setup & Fixtures
	let usage = Usage {
		prompt_tokens: Some(1000),
		completion_tokens: Some(500),
		prompt_tokens_details: None,
		..Default::default()
	};

	// -- Exec
	let ai_cost = compute("openai", "gpt-4o", &usage)?;

	// -- Check
	let price = ai_cost.total;
	// gpt-4o pricing: input_normal: 2.5, output_normal: 10.0
	// Expected: (1000 * 2.5 / 1_000_000) + (500 * 10.0 / 1_000_000) = 0.0025 + 0.005 = 0.0075
	let expected = 0.0075;
	assert!((price - expected).abs() < f64::EPSILON);
	assert!(ai_cost.input_cache_write == 0.0);
	assert!(ai_cost.input_cache_saving == 0.0);
	assert_eq!(ai_cost.tier, None);

	Ok(())
}

#[test]
fn test_pricing_core_cost_with_cached() -> TestResult {
	// -- Setup & Fixtures
	let fx_prompt_normal_tokens = 1000;
	let fx_completion_tokens = 500;
	let fx_cached_tokens = 400;
	let usage = Usage {
		prompt_tokens: Some(fx_prompt_normal_tokens + fx_cached_tokens),
		completion_tokens: Some(fx_completion_tokens),
		prompt_tokens_details: Some(PromptTokensDetails {
			cached_tokens: Some(fx_cached_tokens),
			..Default::default()
		}),
		..Default::default()
	};

	// -- Exec
	let ai_cost = compute("openai", "gpt-4o-mini", &usage)?;

	// -- Check
	let price = ai_cost.total;
	// gpt-4o-mini pricing: input_normal: 0.15, input_cached: 0.075, output_normal: 0.6
	let cached = fx_cached_tokens as f64 * 0.075 / 1_000_000.0;
	let prompt = fx_prompt_normal_tokens as f64 * 0.150 / 1_000_000.0;
	let completion = fx_completion_tokens as f64 * 0.6 / 1_000_000.0;
	let expected = cached + prompt + completion;
	let expected = (expected * 1_000_000.0).round() / 1_000_000.0;
	assert!((price - expected).abs() < f64::EPSILON);
	assert!(ai_cost.input_cache_saving > 0.0);
	assert!(ai_cost.input_cache_write == 0.0);

	Ok(())
}

#[test]
fn test_pricing_core_cost_with_cache_creation() -> TestResult {
	let usage = Usage {
		prompt_tokens: Some(600),
		prompt_tokens_details: Some(PromptTokensDetails {
			cached_tokens: Some(400),
			cache_creation_tokens: Some(200),
			..Default::default()
		}),
		..Default::default()
	};

	let ai_cost = compute("openai", "gpt-4o-mini", &usage)?;

	let gross_saving = 400.0 * (0.15 - 0.075) / 1_000_000.0;
	let expected = (gross_saving * 1_000_000.0_f64).round() / 1_000_000.0;
	assert!((ai_cost.input_cache_saving - expected).abs() < f64::EPSILON);
	// No explicit cache write price, so cache creation tokens are billed as normal input (no surcharge).
	assert!(ai_cost.input_cache_write == 0.0);
	assert!((ai_cost.input_normal - 200.0 * 0.15 / 1_000_000.0).abs() < 1e-9);

	Ok(())
}

#[test]
fn test_cost_compute_zai_glm_5_3_flash() -> TestResult {
	// -- Setup & Fixtures
	let usage = Usage {
		prompt_tokens: Some(1000),
		completion_tokens: Some(500),
		prompt_tokens_details: None,
		..Default::default()
	};
	let fx_expected_input = 1000. * 0.15 / 1_000_000.;
	let fx_expected_output = 500. * 0.50 / 1_000_000.;
	let fx_total = fx_expected_input + fx_expected_output;

	// -- Exec
	let ai_cost = compute("zai", "glm-5.3-flash", &usage)?;

	// -- Check
	let price = ai_cost.total;
	assert!((price - fx_total).abs() < f64::EPSILON);
	assert_eq!(ai_cost.input_normal, fx_expected_input);
	assert_eq!(ai_cost.output_normal, fx_expected_output);

	Ok(())
}

#[test]
fn test_cost_compute_with_pricing_cache_write_explicit() -> TestResult {
	// -- Setup & Fixtures
	let usage = Usage {
		prompt_tokens: Some(600),
		prompt_tokens_details: Some(PromptTokensDetails {
			cache_creation_tokens: Some(200),
			..Default::default()
		}),
		..Default::default()
	};

	// -- Exec
	let ai_cost = compute_with_pricing(&FX_MODEL, &usage);

	// -- Check
	assert!((ai_cost.input_cache_write - 0.0004).abs() < 1e-9);
	assert!((ai_cost.input_normal - 0.0004).abs() < 1e-9);
	assert!((ai_cost.input_cache_saving + 0.0002).abs() < 1e-9);

	Ok(())
}

#[test]
fn test_cost_compute_with_pricing_cache_write_fallback() -> TestResult {
	// -- Setup & Fixtures
	let usage = Usage {
		prompt_tokens: Some(600),
		prompt_tokens_details: Some(PromptTokensDetails {
			cache_creation_tokens: Some(200),
			..Default::default()
		}),
		..Default::default()
	};

	// -- Exec
	let ai_cost = compute_with_pricing(&FX_MODEL_NO_CACHE_WRITE, &usage);

	// -- Check
	assert!(ai_cost.input_cache_write == 0.0);
	assert!((ai_cost.input_normal - 0.0006).abs() < 1e-9);
	assert!(ai_cost.input_cache_saving == 0.0);

	Ok(())
}

#[test]
fn test_cost_compute_with_pricing_tier_at_threshold() -> TestResult {
	// -- Setup & Fixtures
	let usage = Usage {
		prompt_tokens: Some(1000),
		completion_tokens: Some(100),
		..Default::default()
	};

	// -- Exec
	let ai_cost = compute_with_pricing(&FX_MODEL, &usage);

	// -- Check
	assert!((ai_cost.input_normal - 0.001).abs() < 1e-9);
	assert!((ai_cost.output_normal - 0.0005).abs() < 1e-9);
	assert!((ai_cost.total - 0.0015).abs() < 1e-9);
	assert_eq!(ai_cost.tier, None);

	Ok(())
}

#[test]
fn test_cost_compute_with_pricing_tier_above_threshold() -> TestResult {
	// -- Setup & Fixtures
	let usage = Usage {
		prompt_tokens: Some(1001),
		completion_tokens: Some(100),
		..Default::default()
	};

	// -- Exec
	let ai_cost = compute_with_pricing(&FX_MODEL, &usage);

	// -- Check
	assert!((ai_cost.input_normal - 0.002002).abs() < 1e-9);
	assert!((ai_cost.output_normal - 0.001).abs() < 1e-9);
	assert!((ai_cost.total - 0.003002).abs() < 1e-9);
	assert_eq!(ai_cost.tier, Some(TierInfo { tier_index: 0 }));

	Ok(())
}

#[test]
fn test_cost_bedrock_pricing_target_model_ids() -> TestResult {
	// -- Setup & Fixtures
	let cases = [
		("global.openai.gpt-6-luna", Some(("openai", "gpt-6-luna"))),
		("us.anthropic.claude-haiku-5-5", Some(("anthropic", "claude-haiku-5-5"))),
		("openai.gpt-6-luna.v1", Some(("openai", "gpt-6-luna.v1"))),
		("anthropic.claude-haiku-5-5", Some(("anthropic", "claude-haiku-5-5"))),
		("us.meta.llama", None),
		("us.global.openai.gpt-6-luna", None),
		("openai.", None),
	];

	// -- Exec & Check
	for (model_name, expected) in cases {
		assert_eq!(bedrock_pricing_target(model_name), expected, "{model_name}");
	}

	Ok(())
}

#[test]
fn test_cost_compute_bedrock_upstream_pricing() -> TestResult {
	// -- Setup & Fixtures
	let anthropic = PROVIDERS
		.iter()
		.find(|provider| provider.name == "anthropic")
		.ok_or("Should have Anthropic pricing")?;
	let anthropic_model = anthropic
		.models
		.iter()
		.find(|model| !model.tiers.is_empty())
		.or_else(|| anthropic.models.first())
		.ok_or("Should have an Anthropic model")?;
	let cases = [
		("global", "openai", "gpt-4o-mini", 1_000, None),
		(
			"us",
			"anthropic",
			anthropic_model.name,
			anthropic_model.tiers.first().map_or(1_000, |tier| tier.above_prompt_tokens + 1),
			anthropic_model.tiers.first().map(|_| TierInfo { tier_index: 0 }),
		),
	];

	// -- Exec & Check
	for (profile, provider, model, prompt_tokens, expected_tier) in cases {
		let usage = Usage {
			prompt_tokens: Some(prompt_tokens.try_into()?),
			completion_tokens: Some(500),
			prompt_tokens_details: Some(PromptTokensDetails {
				cached_tokens: Some(200),
				cache_creation_tokens: Some(200),
				..Default::default()
			}),
			..Default::default()
		};
		let direct_cost = compute(provider, model, &usage)?;
		assert_eq!(direct_cost.tier, expected_tier);

		for adapter in ["bedrock_api", "bedrock_sigv4"] {
			let model_id = format!("{adapter}::{profile}.{provider}.{model}-pricing-test-suffix");
			let bedrock_cost = compute(adapter, &model_id, &usage)?;

			assert_eq!(bedrock_cost.total, direct_cost.total, "{model_id}");
			assert_eq!(
				bedrock_cost.input_cache_read, direct_cost.input_cache_read,
				"{model_id}"
			);
			assert_eq!(
				bedrock_cost.input_cache_write, direct_cost.input_cache_write,
				"{model_id}"
			);
			assert_eq!(bedrock_cost.tier, direct_cost.tier, "{model_id}");
		}
	}

	Ok(())
}

#[test]
fn test_cost_compute_bedrock_catalog_pricing() -> TestResult {
	// -- Setup & Fixtures
	let usage = Usage {
		prompt_tokens: Some(1_000),
		completion_tokens: Some(500),
		prompt_tokens_details: Some(PromptTokensDetails {
			cached_tokens: Some(200),
			cache_creation_tokens: Some(100),
			..Default::default()
		}),
		..Default::default()
	};
	let cases = [
		"nova-2-lite",
		"amazon.nova-2-lite-v1:0",
		"us.amazon.nova-2-lite-v1:0",
		"global.amazon.nova-2-lite",
		"global.amazon.nova-2-lite-v1:0",
		"global.amazon.nova-2-lite-xhigh",
		"global.amazon.nova-2-lite-xhigh-v1:0",
		"global.amazon.nova-2-lite-v1:0-xhigh",
		"us.amazon.nova-2-lite-v1:0-high",
	];

	// -- Exec & Check
	for adapter in ["bedrock_api", "bedrock_sigv4"] {
		for model_name in cases {
			let model_id = format!("{adapter}::{model_name}");
			let cost = compute(adapter, &model_id, &usage)?;

			assert_eq!(cost.input_normal, 0.00024, "{model_id}");
			assert_eq!(cost.input_cache_read, 0.000015, "{model_id}");
			assert_eq!(cost.input_cache_write, 0.0, "{model_id}");
			assert_eq!(cost.output_normal, 0.00125, "{model_id}");
			assert_eq!(cost.total, 0.001505, "{model_id}");
			assert_eq!(cost.tier, None, "{model_id}");
		}
	}

	Ok(())
}

#[test]
fn test_cost_compute_bedrock_catalog_pricing_by_profile() -> TestResult {
	// -- Setup & Fixtures
	let usage = Usage {
		prompt_tokens: Some(1_000),
		completion_tokens: Some(500),
		..Default::default()
	};
	let cases = [("global.amazon.ergo-1.0-v1:0", 0.0025), ("us.amazon.ergo-1.0-v1:0", 0.00275)];

	// -- Exec & Check
	for adapter in ["bedrock_api", "bedrock_sigv4"] {
		for (model_name, expected_total) in cases {
			let cost = compute(adapter, model_name, &usage)?;
			assert_eq!(cost.total, expected_total, "{adapter}::{model_name}");
		}
	}

	Ok(())
}

#[test]
fn test_cost_compute_bedrock_model_not_found() -> TestResult {
	// -- Setup & Fixtures
	let usage = Usage::default();
	let cases = [
		"us.meta.llama",
		"global.openai.unknown-model",
		"gpt-4o-mini",
		"nova-2-lite-unknown",
		"amazon.nova-2-lite-unknown-v1:0",
		"us.amazon.nova-2-lite-unknown-v1:0",
		"us.amazon.nova-2-lite-v1:0-unknown",
		"eu.amazon.nova-2-lite-v1:0",
		"eu.amazon.nova-2-lite-v1:0-xhigh",
		"ergo-1.0",
		"amazon.ergo-1.0-v1:0",
		"amazon-ergo-1.0",
		"us.amazon.amazon-ergo-1.0-v1:0",
	];

	// -- Exec & Check
	for adapter in ["bedrock_api", "bedrock_sigv4"] {
		for model_name in cases {
			let model_id = format!("{adapter}::{model_name}");
			let result = compute(adapter, &model_id, &usage);

			assert!(matches!(
				result,
				Err(Error::ModelNotFound(provider, model)) if provider == adapter && model == model_name
			));
		}
	}

	Ok(())
}

// -- Test Support
const FX_TIERS: &[PricingTier] = &[PricingTier {
	above_prompt_tokens: 1_000,
	prices: TokenPrices {
		input_normal: 2.0,
		input_cached: Some(0.2),
		input_cache_write: Some(4.0),
		output_normal: 10.0,
		output_reasoning: None,
	},
}];

const FX_MODEL: ModelPricing = ModelPricing {
	name: "fx-model",
	prices: TokenPrices {
		input_normal: 1.0,
		input_cached: Some(0.1),
		input_cache_write: Some(2.0),
		output_normal: 5.0,
		output_reasoning: None,
	},
	tiers: FX_TIERS,
};

const FX_MODEL_NO_CACHE_WRITE: ModelPricing = ModelPricing {
	name: "fx-model-no-cache-write",
	prices: TokenPrices {
		input_normal: 1.0,
		input_cached: Some(0.1),
		input_cache_write: None,
		output_normal: 5.0,
		output_reasoning: None,
	},
	tiers: &[],
};
