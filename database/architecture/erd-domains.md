# ERD domain notes

ERD utama berada pada `erd.mmd`. Domain boundaries:

- Identity/RBAC: user-role-permission junctions; no role enum columns on users.
- Catalog/geography: normalized category, unit, commodity; region hierarchy and market type.
- Price: observation owns provenance and lifecycle; import batch is ingestion metadata, not a separate price fact.
- Farmer: account-to-profile one-to-one; harvest distinct from sale; farmer crops many-to-many.
- Report/review: report may produce one observation; append-only review events preserve decisions.
- Trust/audit: verification is an explicit target-specific record; audit is append-oriented and separately permissioned.

A stage-to-stage price comparison is a query over compatible independent observations. There is intentionally no physical-lot chain table, as the product does not claim shipment-level traceability in V1.
