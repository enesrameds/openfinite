## Usage limits

The paid models you use on Go share one allowance. On Go Teams, each member has their own allowance across models.

- The **5-hour limit** is 20% of your monthly allowance. The window starts when you first use your allowance and lasts five hours.
- The **weekly limit** is 50% of your monthly allowance. It resets on Monday at 00:00 UTC.
- Your **monthly allowance** resets every month of your billing cycle.

Switching models draws from the same allowance. If you reach a limit, you can use a free model or turn on
[Use balance](#usage-beyond-limits) to use your workspace balance until you have allowance available again.

Each model's [monthly limit](https://opencode.ai/console/go#limits) shows how much usage your plan covers if you use only that model over the month.
For example, $1.50 of usage on a model with a $15 limit uses 10% of your monthly allowance. So does $6 on a model
with a $60 limit. Go responses report how much each request counted in [`opencode.allowance`](/console/api/inference#cost).

[Token prices](https://opencode.ai/console/go#pricing) are per 1M tokens and are the same for Go, Go Plus, and Go Teams.

[Decision](#decision-models) and [embedding](#embedding-models) models come at list price, with no Go discount: their
monthly limit matches what you pay, $10 on Go and $40 on Go Plus. On Go Teams it's $15, $5 higher than Go as on every
model.

**Beam Contributor:** Free. Not available in Angola, Belarus, Cambodia, China (including Hong Kong and Macau), Cuba, the Democratic Republic of the Congo, Equatorial Guinea, Iran, Iraq, Laos, Libya, Nigeria, North Korea, Russia, Syria, Turkmenistan, Uzbekistan, Venezuela, or the Crimea, Donetsk, and Luhansk regions of Ukraine.

**SubQ Savant 1.4 Free:** Free for a limited time.

**Muse Ember 1.1 Free:** Free for a limited time. Availability is limited to regions permitted by Meta's [Geographic Use Policy](https://ai.developer.meta.com/legal/geographic-use-policy).

### Estimated requests

Console's Go page [estimates requests per 5 hours](https://opencode.ai/console/go#limits) for each model, based on
typical Go usage patterns. Actual usage varies.

You can track your current usage in the [console](https://opencode.ai/console), or with the [usage endpoint](#usage).

<Callout type="tip">If you reach the usage limit, you can continue using the free models.</Callout>

Usage limits may change as we learn from early usage and feedback.

- **Grok 4.7:** ZDR disables important API features that depend on stored data, including the stateful Responses API, Files and Collections, and the Batch API. [Learn more](https://docs.x.ai/developers/faq/security#what-is-zero-data-retention-zdr).
- **GPT 6 Luna / GPT 5.6 Luna:** Abuse monitoring logs are generated for all API feature usage and retained for up to 30 days. [Learn more](https://developers.openai.com/api/docs/guides/your-data#data-retention-controls-for-abuse-monitoring).
- **Claude Haiku 5.5:** Requests are retained for 30 days in accordance with [Anthropic's Data Policies](https://docs.anthropic.com/en/docs/claude-code/data-usage).
- **Gemini 4 Argon:** Requests are retained for up to 55 days for abuse monitoring in accordance with [Google's Gemini API Terms](https://ai.google.dev/gemini-api/terms).
- **Muse Spark 1.3 Contributor:** Heavily discounted token pricing in exchange for permission to use your prompts and completions to train future Meta models. Availability is limited to regions permitted by Meta's [Geographic Use Policy](https://ai.developer.meta.com/legal/geographic-use-policy). [Learn more](https://dev.meta.ai/docs/pricing-rate-limits#contributor-tier).
- **Muse Spark 1.2 Contributor:** Heavily discounted token pricing in exchange for permission to use your prompts and completions to train future Meta models. Availability is limited to regions permitted by Meta's [Geographic Use Policy](https://ai.developer.meta.com/legal/geographic-use-policy). [Learn more](https://dev.meta.ai/docs/pricing-rate-limits#contributor-tier).
- **Iceman Contributor Free:** Free for a limited time in exchange for permission to use your prompts and completions to improve the model.
- **SubQ Savant 1.4 Free:** Free for a limited time. No data training: your prompts and completions are not used to train models, but requests are retained and may be reviewed by the provider to detect misuse.
- **Muse Ember 1.1 Free:** Free for a limited time. No data training: your prompts and completions are not used to train models. Data is retained for 30 days. Availability is limited to regions permitted by Meta's [Geographic Use Policy](https://ai.developer.meta.com/legal/geographic-use-policy).
- **Beam Contributor:** Free in exchange for permission to use your prompts and completions to train models. Data is retained for 30 days in accordance with [Reflection's Terms of Service](https://reflection.ai/legal/commercial-terms-of-service).
