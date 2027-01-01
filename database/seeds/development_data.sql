-- DEMO ONLY. Prices and source names here are illustrative, not operational/official data.
-- Commodity/region IDs must be resolved from reference tables by slug/code in a local fixture loader.
-- Region entries intentionally omit official_code until an authoritative reference dataset is selected.
INSERT INTO data_sources(code,name,source_type,description,collection_method,is_active) VALUES
('demo-market-watch','Pantauan pasar ilustratif','field_survey','Fixture demonstrasi; tidak mewakili sumber pasar aktual.','demo_fixture',TRUE),
('demo-community','Laporan komunitas contoh','community','Fixture demonstrasi; belum ada laporan pengguna nyata.','demo_fixture',TRUE);
-- No users/passwords, official region codes, or prices are seeded by default.
