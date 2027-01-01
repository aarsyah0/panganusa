-- Public price observations for commodity and region; bind ? placeholders with SQLx.
SELECT po.id, po.price_amount, u.symbol, po.observed_at, m.name market,
       ml.code market_level, ds.name source, po.verification_state
FROM price_observations po JOIN units u ON u.id=po.unit_id
JOIN market_levels ml ON ml.id=po.market_level_id JOIN data_sources ds ON ds.id=po.source_id
LEFT JOIN markets m ON m.id=po.market_id
WHERE po.commodity_id=? AND po.region_id=? AND po.publication_state='published'
  AND po.deleted_at IS NULL AND po.observed_at>=? AND po.observed_at<?
ORDER BY po.observed_at DESC LIMIT ?;

-- Compare only same commodity/grade/unit/level and a caller-defined observation period.
SELECT r.name region, m.name market, po.price_amount, u.symbol, po.observed_at,
       ds.name source, po.verification_state
FROM price_observations po JOIN regions r ON r.id=po.region_id
JOIN units u ON u.id=po.unit_id JOIN data_sources ds ON ds.id=po.source_id
LEFT JOIN markets m ON m.id=po.market_id
WHERE po.commodity_id=? AND po.grade <=> ? AND po.unit_id=? AND po.market_level_id=?
  AND po.observed_at>=? AND po.observed_at<? AND po.publication_state='published'
  AND po.deleted_at IS NULL ORDER BY po.price_amount;

-- Community moderation queue, keyset pagination.
SELECT id,public_id,commodity_id,region_id,reported_price,observed_at,status,created_at
FROM community_reports WHERE status IN ('pending','under_review') AND id>? ORDER BY id LIMIT ?;

-- Private farmer sales; enforce authorization in the service before executing.
SELECT id,commodity_id,quantity,unit_id,unit_price,total_amount,transaction_at,verification_state
FROM sales_transactions WHERE seller_farmer_id=? AND deleted_at IS NULL
AND transaction_at>=? AND transaction_at<? ORDER BY transaction_at DESC;

-- Dashboard report counts.
SELECT status,COUNT(*) total FROM community_reports GROUP BY status;
