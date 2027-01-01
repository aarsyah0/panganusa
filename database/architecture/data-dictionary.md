# Data dictionary

Seluruh tabel memakai InnoDB, `utf8mb4_unicode_ci`. Waktu `DATETIME(6)` dalam UTC. `id` adalah unsigned auto-increment kecuali disebut lain. `created_at` umumnya NOT NULL default `CURRENT_TIMESTAMP(6)`; `updated_at` otomatis berubah jika ada. FK/unique/index/check dijelaskan di migration/schema.

| Tabel | Kolom dan arti |
|---|---|
| `users` | `id` PK; `email` wajib unik; `phone_e164` nullable unik; `password_hash` wajib hash backend; `display_name`; `account_status` active/suspended/pending/closed; `last_login_at` nullable; `created_at`, `updated_at`; `deleted_at` nullable soft delete. |
| `roles` | `id` PK; `code` unik machine identifier; `name`; `description` nullable; `is_system`; `created_at`. |
| `permissions` | `id` PK; `code` unik; `description`. |
| `user_roles` | `user_id` FK, `role_id` FK, composite PK; `granted_by` nullable FK; `granted_at`. |
| `role_permissions` | `role_id`, `permission_id` FKs, composite PK. |
| `units` | `id` PK; `code` unik; `name`; `symbol`; `dimension`; `is_active`. |
| `commodity_categories` | `id` PK; `code` unik; `name`; `description` nullable; `is_active`. |
| `commodities` | `id` PK; `category_id` FK; `base_unit_id` FK; `slug` unique; `name`; `description` nullable; `is_active`; timestamps. |
| `market_levels` | `id` PK; `code` unique; `name`; `sort_order` unique. |
| `market_types` | `id` PK; `code` unique; `name`. |
| `reference_statuses` | composite PK `domain_code`,`status_code`; `display_name`; per-domain unique `sort_order`. Seed/documentation catalogue; transactional status columns retain stable checked codes. |
| `regions` | `id` PK; `parent_id` nullable self-FK; `region_level`; `official_code` nullable unique; `name`; `is_active`; `created_at`. |
| `markets` | `id` PK; `region_id`,`market_type_id` FKs; `code` nullable unique; `name`; `address` nullable; `latitude`,`longitude` nullable DECIMAL; `is_active`; timestamps. |
| `data_sources` | `id` PK; `code` unique; `name`; `source_type`; `description`,`url`,`contact_info`,`collection_method`,`trust_class` nullable; `is_active`; `last_synchronized_at` nullable; `metadata` nullable JSON; timestamps. |
| `price_import_batches` | `id` PK; `source_id` FK; `batch_key`; status; start/finish; input/accepted counts; error summary nullable; unique source+batch key. |
| `price_observations` | `id` PK; commodity/region/source/market-level/unit FKs; `market_id`,`submitted_by_user_id` nullable FKs; `price_amount DECIMAL(15,2)`; `currency CHAR(3)` IDR; `price_kind`; `observation_kind`; grade/notes nullable; `observed_at`; `verification_state`; `publication_state`; timestamps; `deleted_at` nullable. |
| `farmers` | `id` PK; unique `user_id` FK; `region_id` FK; `farm_name`,`public_display_name` nullable; optional `land_area_hectares DECIMAL(10,3)`; `farm_scale`,`profile_description` nullable; verification state; private-by-default `is_public`; timestamps; `deleted_at` nullable. |
| `farmer_commodities` | `farmer_id`,`commodity_id` FKs composite PK; `is_primary`; `created_at`. |
| `harvests` | `id` PK; farmer/commodity/region/unit FKs; `harvest_date`; estimated and actual quantity nullable DECIMAL(15,3); grade/notes nullable; status; timestamps; soft-delete time. |
| `sales_transactions` | `id` PK; seller farmer FK; optional harvest/buyer/market FKs; commodity/region/unit FKs; quantity DECIMAL(15,3); unit price DECIMAL(15,2); currency IDR; generated `total_amount`; buyer type/grade/private notes nullable; transaction time; verification/status; timestamps; soft-delete time. |
| `file_attachments` | `id` PK; optional uploader FK; unique private `storage_key`; original filename; media type; byte size; optional SHA-256; created/deleted time. Binary not in DB. |
| `sales_evidence` | sale and attachment FKs composite PK; evidence type; created time. |
| `community_reports` | `id` PK; unique public ULID; optional reporter/reviewer FKs; commodity/region/level/unit FKs; optional market FK; reported price DECIMAL(15,2), IDR; price kind; grade/description/review notes nullable; observation time; workflow status; reviewed time nullable; optional unique resulting observation FK; timestamps. |
| `community_report_evidence` | report/attachment FKs composite PK; created time. |
| `community_report_reviews` | `id` PK; report/reviewer FKs; previous status nullable; new status; notes/result observation nullable; review time. Append-only per decision. |
| `verification_records` | `id` PK; exactly one nullable target FK (price observation XOR sales transaction); verifier FK; target-specific status; method; summary/notes nullable; verified and created timestamps. |
| `verification_attachments` | verification/attachment FKs composite PK. |
| `audit_logs` | `id` PK; actor FK nullable; action code; entity type and nullable entity ID; UTC occurrence time; request ID nullable; summary; optional JSON changes. Append-only by DB privilege. |

## Status and nullable policy

No password or contact detail is nullable except phone. Public market data can have no submitter. Reporters can be anonymous. Markets can be unknown for a valid observation/report. Grades and notes are optional. Buyer identity is optional. Observation verification and publication are separate. A report can be approved without resulting observation until the service successfully creates one in the same transaction; approval handler must retry safely.
