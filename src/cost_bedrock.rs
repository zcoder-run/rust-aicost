use super::find_model_entry;
use crate::ModelPricing;
use crate::data::data_bedrock;

pub(super) fn is_bedrock(provider_type: &str) -> bool {
	matches!(provider_type, "bedrock_api" | "bedrock_sigv4")
}

pub(super) fn find_bedrock_model_entry(model_name: &str) -> Option<&'static ModelPricing> {
	find_bedrock_catalog_entry(model_name).or_else(|| {
		let (provider, model_name) = bedrock_pricing_target(model_name)?;
		find_model_entry(provider, model_name)
	})
}

pub(super) fn bedrock_pricing_target(model_name: &str) -> Option<(&str, &str)> {
	let (prefix, suffix) = model_name.split_once('.')?;
	let (provider, model_name) = match prefix {
		"openai" | "anthropic" => (prefix, suffix),
		"" => return None,
		_ => suffix.split_once('.')?,
	};

	match provider {
		"openai" | "anthropic" if !model_name.is_empty() => Some((provider, model_name)),
		_ => None,
	}
}

// region:    --- Support

fn find_bedrock_catalog_entry(model_name: &str) -> Option<&'static ModelPricing> {
	let model_key = bedrock_catalog_key(model_name);
	find_bedrock_catalog_entry_by_key(model_key).or_else(|| {
		let model_key = strip_reasoning_effort_suffix(model_name)
			.map(bedrock_catalog_key)
			.or_else(|| strip_reasoning_effort_suffix(model_key))?;
		find_bedrock_catalog_entry_by_key(model_key)
	})
}

fn strip_reasoning_effort_suffix(model_name: &str) -> Option<&str> {
	let (model_name, effort) = model_name.rsplit_once('-')?;
	match effort {
		"none" | "minimal" | "low" | "medium" | "high" | "xhigh" => Some(model_name),
		_ => None,
	}
}

fn find_bedrock_catalog_entry_by_key(model_key: &str) -> Option<&'static ModelPricing> {
	let model_key = if model_key == "global.amazon.nova-2-lite"
		&& !data_bedrock::BEDROCK.models.iter().any(|model| model.name == model_key)
	{
		"us.amazon.nova-2-lite"
	} else {
		model_key
	};
	let amazon_alias = model_key.strip_prefix("amazon.").unwrap_or(model_key);
	let mut matching = data_bedrock::BEDROCK.models.iter().filter(|model| {
		model.name == model_key
			|| model
				.name
				.split_once('.')
				.and_then(|(_, rest)| rest.strip_prefix("amazon."))
				.is_some_and(|alias| alias == amazon_alias)
	});
	let model = matching.next()?;

	// Conflicting entries cannot be priced reliably without a more specific catalog key.
	if matching.next().is_some() {
		return None;
	}

	Some(model)
}

fn bedrock_catalog_key(model_name: &str) -> &str {
	// Only strip an AWS version suffix of the form `-vN:N`, not the model's own version.
	if let Some((key, suffix)) = model_name.rsplit_once("-v")
		&& let Some((version, revision)) = suffix.split_once(':')
		&& [version, revision]
			.into_iter()
			.all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
	{
		key
	} else {
		model_name
	}
}

// endregion: --- Support
