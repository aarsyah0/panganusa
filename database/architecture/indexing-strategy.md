# Indeks dan query

## Pilihan indeks

Index dibuat untuk filter/join yang diminta: (commodity, region, observed_at), (market, observed_at), (market level, observed_at), source/time, submitter/time; report status/time, reporter/time, commodity-region-time; harvest farmer/date; sales farmer/date serta commodity-region/date; audit actor/time, entity/time, action/time. Foreign-key lookup memiliki index PK/unique atau index pendamping sesuai kebutuhan InnoDB. Hindari index di notes, JSON, deskripsi dan field status low-cardinality sendirian. Pantau `EXPLAIN ANALYZE` dan cardinality ketika data nyata tersedia.

## Contoh query SQL

```sql
-- Harga publik untuk commodity dan region; filter validitas secara eksplisit.
SELECT po.id, po.price_amount, u.symbol, po.observed_at, m.name AS market,
       ml.code AS market_level, ds.name AS source, po.verification_state
FROM price_observations po
JOIN units u ON u.id=po.unit_id JOIN market_levels ml ON ml.id=po.market_level_id
JOIN data_sources ds ON ds.id=po.source_id LEFT JOIN markets m ON m.id=po.market_id
WHERE po.commodity_id=? AND po.region_id=? AND po.publication_state='published'
  AND po.deleted_at IS NULL AND po.observed_at >= ? AND po.observed_at < ?
ORDER BY po.observed_at DESC LIMIT ?;

-- Harga per market dan rentang waktu.
SELECT market_id, price_amount, observed_at FROM price_observations
WHERE market_id=? AND publication_state='published' AND observed_at BETWEEN ? AND ?
ORDER BY observed_at DESC;

-- History komoditas/wilayah/level; hanya membandingkan unit/grade yang sama.
SELECT po.observed_at, po.price_amount, u.code, po.grade
FROM price_observations po JOIN units u ON u.id=po.unit_id
WHERE po.commodity_id=? AND po.region_id=? AND po.market_level_id=? AND u.id=?
  AND po.grade <=> ? AND po.publication_state='published' AND po.deleted_at IS NULL
ORDER BY po.observed_at;

-- Queue report admin; keyset pagination.
SELECT id,public_id,commodity_id,region_id,reported_price,observed_at,status,created_at
FROM community_reports WHERE status IN ('pending','under_review') AND id > ?
ORDER BY id LIMIT ?;

-- Reports milik user dan harvest/sales farmer per tanggal.
SELECT * FROM community_reports WHERE reporter_user_id=? ORDER BY created_at DESC LIMIT ?;
SELECT * FROM harvests WHERE farmer_id=? AND deleted_at IS NULL AND harvest_date BETWEEN ? AND ? ORDER BY harvest_date DESC;
SELECT * FROM sales_transactions WHERE seller_farmer_id=? AND deleted_at IS NULL AND transaction_at >= ? AND transaction_at < ? ORDER BY transaction_at DESC;

-- Dashboard aggregate (avoid counting unverified as verified).
SELECT status,COUNT(*) FROM community_reports GROUP BY status;
SELECT verification_state,COUNT(*) FROM price_observations WHERE deleted_at IS NULL GROUP BY verification_state;

-- Audit timeline.
SELECT action_code,entity_type,entity_id,occurred_at,summary FROM audit_logs
WHERE actor_user_id=? AND occurred_at >= ? ORDER BY occurred_at DESC LIMIT ?;
```

Waktu query menggunakan UTC. Harga antarregion hanya layak dibandingkan bila commodity, grade (gunakan NULL-safe equality), unit, market level, dan observation window disamakan. Aggregate mahal belum disimpan terpisah; pertimbangkan tabel summary hanya setelah load test dan definisi metodologi tersedia.
