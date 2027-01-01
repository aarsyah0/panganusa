# API standards

Prefix routes with `/api/v1`. Success body: `{ "success": true, "message": "...", "data": ... }`. Error body: `{ "success": false, "message": "...", "error": { "code": "..." } }`. Health liveness/readiness return 200/503 respectively. Request IDs are returned in `x-request-id`; supplied IDs are limited to safe ASCII characters and 128 bytes, otherwise generated. Do not put credentials or personal data in URL/query strings.

## Current routes

| Method | Path | Access |
| --- | --- | --- |
| GET | `/health`, `/health/live`, `/health/ready` | Public; readiness probes MariaDB |
| POST | `/auth/register`, `/auth/login`, `/auth/logout` | Public; login session uses HttpOnly cookie |
| GET | `/auth/me` | Active session |
| PATCH | `/auth/profile` | Active session; self only |
| POST | `/auth/change-password` | Active session; current password required; revokes sessions |
| GET | `/commodities` | Public, active rows only; `search`, `category`, `page`, `limit` |
| GET | `/commodities/{slug}` | Public, active row only |
| POST/PATCH/DELETE | `/commodities[/{id}]` | `commodity.manage`; DELETE is soft deactivation |
| GET | `/regions` | Public; optional `parent_id`, `level` |
| GET | `/markets` | Public; optional `region_id`, `search`, `page`, `limit` |
| GET | `/prices` | Public, published non-deleted observations only; optional `commodity`, `region_id`, `market_id`, `market_level`, `date_from`, `date_to`, `page`, `limit` |
| GET | `/prices/history` | Public daily average/min/max/sample count for a commodity over `days` (1–365) |
| GET | `/price-chain` | Public stage averages with matching commodity/region/unit/grade and observation window |
| POST/GET | `/reports` | Active session with `report.create` to submit; authenticated user sees their own reports |
| GET | `/reports/pending` | `report.review` |
| POST | `/reports/{id}/review` | `report.review`; decisions: under_review, approved, rejected, needs_correction |
| GET/POST/PATCH | `/farmer/profile` | `farmer.profile.manage`; profile is scoped to authenticated account |
| GET/POST | `/farmer/harvests` | `harvest.manage`; rows are scoped to owned farmer profile |
| PATCH | `/farmer/harvests/{id}/status` | `harvest.manage`; controlled harvest status transitions |
| GET/POST | `/farmer/sales` | `sale.manage`; rows are scoped to owned farmer profile |

Commodity and list responses currently use an `items/page/limit/total` envelope for pagination. Price observation amounts and region coordinates are serialized as decimal strings to avoid binary floating point conversion. Price reads represent observations; they do not assert that a transaction occurred. Date filters use `YYYY-MM-DD`. The price endpoint returns at most 100 rows per request. History aggregates published observations by calendar day, and reports sample counts alongside averages so sparse records remain visible.

Community reports are private to the submitting account until review. An approval transaction creates one verified, published observation, a verification record, review history, and an audit entry atomically. Re-reviewing a completed report is rejected. Uploaded evidence is not supported yet. Price-chain rows are grouped over a window and carry sample count and first/last observation timestamps; they are not a traced physical shipment or transaction.

## Authentication notes

Registration creates an active account with the `public` role. It does not grant farmer or administrator access. Login sets a 14-day opaque session cookie; logout revokes the current session. There is no JWT or refresh endpoint in this implementation. Passwords require at least 12 characters and are hashed with Argon2. Cookie sessions require a configured exact CORS origin for cross-origin browser access. For local development, use the same hostname spelling (`localhost` or `127.0.0.1`) for both browser and API.
