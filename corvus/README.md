# Corvus — GOGquest AI Judge

Corvus is the AI evaluation engine for GOGquest. It judges quest submissions against acceptance criteria and returns a binary verdict: **Gold** (pass) or **Grave** (fail).

## How It Works

1. Hunter submits work via the quest board
2. Admin triggers Corvus evaluation from `admin-quest.html`
3. Corvus reads the quest brief + submission from Supabase
4. Corvus calls the Claude API with a structured evaluation prompt
5. Claude returns a JSON verdict with score and reasoning
6. Corvus updates the submission verdict in Supabase
7. If Gold → quest status set to `completed`

## Evaluation Criteria

Corvus checks three things:

1. **Completeness** — does the deliverable address every stated requirement?
2. **Quality** — is it appropriate for the reward size?
3. **Timeliness** — was it submitted before the deadline?

All three must pass for Gold. Any failure = Grave.

## Setup

### Requirements

- PHP 7.4+ with cURL enabled (standard on Hostinger)
- Anthropic API key
- Supabase project with `quests` and `submissions` tables

### Environment Variables

Copy `corvus.php` to your hosting root and configure these constants:

```php
define('ANTHROPIC_API_KEY',    'sk-ant-...');
define('SUPABASE_URL',         'https://your-project.supabase.co');
define('SUPABASE_SERVICE_KEY', 'eyJ...');   // service_role key
define('CORVUS_SECRET',        'your-random-secret');
```

> ⚠️ Never commit real credentials. Use environment variables or server-side config.

### API

**POST** `/corvus.php`

Headers:
```
Content-Type: application/json
X-Corvus-Secret: your-secret
```

Body:
```json
{
  "submission_id": 1
}
```

Response (success):
```json
{
  "status": "ok",
  "submission_id": 1,
  "quest_id": 1,
  "verdict": "gold",
  "note": "The deliverable fully addresses all stated requirements..."
}
```

Response (fail):
```json
{
  "status": "ok",
  "submission_id": 1,
  "quest_id": 1,
  "verdict": "grave",
  "note": "The submission does not meet the acceptance criteria..."
}
```

## Model

Corvus uses `claude-sonnet-4-20250514`. The evaluation prompt is structured to enforce binary verdicts with specific reasoning tied to quest requirements.

## Security

- All requests require `X-Corvus-Secret` header
- Service role key is never exposed to the frontend
- Verdicts are final after the dispute window closes

---

*Corvus always collects.*
