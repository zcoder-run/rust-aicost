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
	let mut matching = data_bedrock::BEDROCK.models.iter().filter(|model| model.name == model_key);
	let model = matching.next()?;

	// Conflicting entries cannot be priced reliably without a more specific catalog key.
	if matching.next().is_some() {
		return None;
	}

	Some(model)
}

fn bedrock_catalog_key(model_name: &str) -> &str {
	let model_name = match model_name.split_once('.') {
		Some((prefix, rest))
			if !prefix.is_empty()
				&& !matches!(prefix, "amazon" | "openai" | "anthropic")
				&& matches!(rest.split_once('.'), Some(("amazon" | "openai" | "anthropic", _))) =>
		{
			rest
		}
		_ => model_name,
	};
	let model_name = model_name.strip_prefix("amazon.").unwrap_or(model_name);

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
