# default

Create/update the json version of this model name/pricing. 

- Capture `cache_write` when the provider publishes it, otherwise `null`.
- Capture prompt-size `tiers` following the schema, only when the provider publishes prompt-size pricing.

# openai

- Make sure all models are all lowercase
- for OpenAI models
  - Now, only 6 or above are marked recent, only the last of each type. Others are false. 
  - Only take the "standards" pricing,
  - set `cache_write: null` when not defined.
  - When the same model has longer-context prices that depend on prompt size, capture them as `tiers` instead of dropping them.
  - ignore the legacy models
  - Do not add the gpt-image-1 or audio models
  - ignore the lines have have dates like text, like `2024-05-13`
  - only take the Text tokens section, ignore the other sections.
  - there are not cash write, so, only input and cached when present, and then the output.
  - Only take the price and names for the lesser context tokens, when there is multiple (do not have the `(.... context ..)` in the name)

# anthropic

- Make sure all models are all lowercase
- For Claude Haiku 5.5, the base prices are for prompts up to 100,000 tokens, and capture one tier with `above_prompt_tokens: 100000` for prompts over 100,000 tokens.
- For Anthropic models, the `5m` cache write price applies to the base prices and every tier, and the cache read price comes from the "Cache hits and refreshes" column.
- For Anthropic
  - Here are the correct patterns to usefor the anthropic models (use use `-` rather than `.` in the model names)
    - `claude-opus-4-5`, ...,  `claude-sonnet-4-5`, `claude-haiku-4-5`
    - `claude-opus-4-1`, `claude-sonnet-4`,
    - `claude-3-7-sonnet`, `claude-opus-4`, `claude-3-5-haiku`
  - So match the model names in the pages to those one.
  - For Anthropic Models (Claude), Make sure to have only one `recent: true` for each model type, Sonnet, Haiku, Opus, Fable. Pick the highest number for each of them to mark as `recent: true`
  - Make sure to remove / not add the "deprecated" ones
  - For Anthropic Models (Claude), the name/value is inverse. For value, and then, label of this value.
  - For Anthropic Models (Claude), when caching write value, put it in `.cache_write`, and then, the cache value goes in `.cached`
  - For Anthropic Models, cache write price, take the `5m` price
  - For Anthropic models (Claude), make sure you get the model names from the model is, and remove the `-2025...`

# bedrock

The model names of bedrock are like this 

"global.openai.gpt-6-luna"
"global.amazon.ergo-1.0"
"us.amazon.ergo-1.0"

Also, if the amazon name have "amazon" you can skip it as we have `amazon.` already in the namespace. 
For example if name in md is `amazon-ergo-1.0` for global the model name is `global.amazon.ergo-1.0"`

So make sure to infer the correct name from the md table. 


# kimi

- Make sure the latest version is marked `recent: true` the rest `recent: false`

# xai

- Make sure only the latest models version have the `recent: true` others should be `recent: false` (per model name)


# fireworks

- Make sure all models are all lowercase
- For Fireworks models:
  - For the Fireworks models, the model name is after the `/models/fireworks/`. So, `/models/fireworks/qwen3-coder-480b-a35b-instruct` the model name will be `qwen3-coder-480b-a35b-instruct`
  - For the Fireworks models, when only one price, it means same price for input and output.
  - For the fireworks models, Look at the version number for each model type, and make the one with the highest number `recent: true` (if only version for that model type, then, `recent: true`) otherwise, false. 
  - make sure only the latest verison of qwen, glm, ...
  - For deepseek model, only the deepseek-v4p1-flash is the `recent: true` others deepsaek are `recent: false`

# together

- Make sure all models are all lowercase
- For Together Models:
  - For together models only add models that have pricing.
  - For together models, when one price, means it is the same for input / output
  - For the together models, the model name is what is in the model name section. make sure to use that name that match the one of the pricing.
  - The together model names are in the <h1>Names</h1> section.
  - Set the flag `recent: true` only for the model names that match the `<h1>recent</h1>` list, and all the other should be `recent: false`
  - Also, only extract the models about Llama, qwen, deepseek, glm, gemma, mixtral, mistral, and openai.

# deepseek

- For now, only the `deepseek-flash` is `recent: true`
- The other models are legacy

# gemini

- Make sure all models are all lowercase
- For models, take the prices after their discounted price. So, their permanent price. 
- all gemini-3  and below are now `recent: false` (nly gemini 4 are `recent: true`)
- If the page shows prices that depend on prompt length, for example "prompts <= 200k" and "> 200k", capture the lower range as the base prices and the higher range as a `tiers` entry, instead of a single price.
- For gemini models,
  - For gemini models there is no `caching write`, so cache value is for the `.cached` property.
  - For Gemini models, do not add the audio or tts model.
  - For gemini models, keep the `.` in the name.
  - Remove the `-preview` suffixes of the model names
  - For gemini models the `pro`, `flash`, and `flash-lite` there can be only one `recent: true` for each of those type. Make sure to take the highest version of each. The rest is `recent: false`
  - For Gemini models, for `gemini-2.5-pro` remove the release number after pro like the `-09...` same for other gemini models. Just have the main one.
  - For the Gemini models, add new models for
    - `gemini-flash-latest` based on `gemini flash 3 preview` pricing.
    - `gemini-flash-lite-latest` based on `gemini-2.5-flash-lite` pricing
    - `gemini-pro-latest` based on `gemini pro 3` pricing.
    - Not that bothg of this latest will be `recent: false` as they ar aboused on the 2.5
  - For gemini models, only add the model that starts with `gemini...`

# groq

- Make sure all models are all lowercase
- For Groq models,
  - For Groq models there are two sections in the markdown, the pricing and the name. Make sure to take the name from the name section, and infer the "display name" to get the pricing.
  - For Groq models, the models that are both section name and price, mark them as `recent: true`, if they are not in the model names, then `recent: false`

# minimax

- Make sure only the lastest M.. is marked `recent: true`

# zai

- Make sure all models are all lowercase
- only take the Text Models (ignore the other models)
- Take the non-discounted pricing
- when cache storage/write is `Cached Input Storage` then, keep it "null" in the json
- Make sure only the lastest glm version of each types is marked `recent: true` 

# kimi

- Cache Hit means when the input is cache (NOT the cache price)
- Make sure only the last model version is marked `recent: true`

