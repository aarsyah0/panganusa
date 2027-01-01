-- Stable reference values only. No official Indonesian administrative region codes are fabricated.
INSERT INTO roles(code,name,description) VALUES
('public','Publik','Pengguna publik'),('farmer','Petani','Pemilik profil petani'),('community_contributor','Kontributor masyarakat','Pengirim laporan harga'),('verifier','Verifikator','Peninjau observation dan laporan'),('administrator','Administrator','Pengelola operasional'),('super_administrator','Super administrator','Pengelola akses tingkat tertinggi')
ON DUPLICATE KEY UPDATE name=VALUES(name),description=VALUES(description);
INSERT INTO permissions(code,description) VALUES
('commodity.read','Membaca komoditas'),('price.read_public','Membaca harga terpublikasi'),('price.manage','Mengelola observation harga'),('report.create','Mengirim laporan komunitas'),('report.review','Meninjau laporan komunitas'),('farmer.profile.manage','Mengelola profil petani sendiri'),('harvest.manage','Mengelola catatan panen sendiri'),('sale.manage','Mengelola transaksi penjualan sendiri'),('source.manage','Mengelola sumber data'),('user.manage','Mengelola akun'),('audit.read','Membaca audit log'),('role.manage','Mengelola role dan permission'),('commodity.manage','Membuat dan mengubah komoditas'),('market.manage','Membuat dan mengubah pasar'),('price.create','Membuat observasi harga'),('price.update','Memperbarui observasi harga')
ON DUPLICATE KEY UPDATE description=VALUES(description);
INSERT INTO units(code,name,symbol,dimension) VALUES ('kg','Kilogram','kg','mass'),('g','Gram','g','mass'),('ton','Ton','t','mass'),('liter','Liter','L','volume'),('piece','Butir','butir','count'),('bundle','Ikat','ikat','count');
INSERT INTO commodity_categories(code,name) VALUES ('staple','Pangan pokok'),('vegetable','Sayuran'),('protein','Protein'),('seasoning','Bumbu'),('other','Lainnya');
INSERT INTO market_levels(code,name,sort_order) VALUES ('farm_gate','Tingkat petani',1),('collector','Pengumpul',2),('distributor','Distributor',3),('wholesaler','Grosir',4),('retail','Pengecer',5),('consumer','Konsumen',6);
INSERT INTO market_types(code,name) VALUES ('traditional','Pasar tradisional'),('modern','Pasar modern'),('wholesale','Pasar grosir'),('producer_center','Sentra produksi'),('producer_location','Lokasi produsen'),('other','Lainnya');
INSERT INTO reference_statuses(domain_code,status_code,display_name,sort_order) VALUES
('report','pending','Menunggu verifikasi',1),('report','under_review','Sedang ditinjau',2),('report','approved','Disetujui',3),('report','rejected','Ditolak',4),('report','needs_correction','Perlu koreksi',5),
('observation_verification','unreviewed','Belum ditinjau',1),('observation_verification','under_review','Sedang ditinjau',2),('observation_verification','verified_observation','Observasi terverifikasi',3),('observation_verification','rejected','Ditolak',4),('observation_verification','needs_correction','Perlu koreksi',5),
('transaction_verification','unreviewed','Belum ditinjau',1),('transaction_verification','under_review','Sedang ditinjau',2),('transaction_verification','verified_transaction','Transaksi terverifikasi',3),('transaction_verification','rejected','Ditolak',4),
('transaction','recorded','Tercatat',1),('transaction','cancelled','Dibatalkan',2),
('harvest','planned','Direncanakan',1),('harvest','in_progress','Berlangsung',2),('harvest','harvested','Dipanen',3),('harvest','completed','Selesai',4),('harvest','cancelled','Dibatalkan',5),
('source','active','Aktif',1),('source','inactive','Nonaktif',2);
INSERT INTO commodities(category_id,base_unit_id,slug,name,description,is_active)
SELECT c.id,u.id,v.slug,v.name,v.description,TRUE FROM (
 SELECT 'beras' slug,'Beras medium' name,'staple' category,'kg' unit,'Beras konsumsi harian mutu medium.' description UNION ALL
 SELECT 'jagung','Jagung','staple','kg','Jagung pangan/pakan; grade ditetapkan pada observasi.' UNION ALL
 SELECT 'cabai-merah','Cabai merah keriting','vegetable','kg','Cabai merah keriting.' UNION ALL
 SELECT 'cabai-rawit','Cabai rawit merah','vegetable','kg','Cabai rawit merah.' UNION ALL
 SELECT 'bawang-merah','Bawang merah','vegetable','kg','Bawang merah.' UNION ALL
 SELECT 'bawang-putih','Bawang putih','vegetable','kg','Bawang putih.' UNION ALL
 SELECT 'telur-ayam','Telur ayam ras','protein','kg','Telur ayam ras.' UNION ALL
 SELECT 'daging-ayam','Daging ayam ras','protein','kg','Daging ayam ras.' UNION ALL
 SELECT 'daging-sapi','Daging sapi','protein','kg','Daging sapi.' UNION ALL
 SELECT 'gula-pasir','Gula pasir','staple','kg','Gula pasir.' UNION ALL
 SELECT 'minyak-goreng','Minyak goreng','staple','liter','Minyak goreng; jenis dicatat pada grade/varian.' UNION ALL
 SELECT 'kedelai','Kedelai','staple','kg','Kedelai.'
) v JOIN commodity_categories c ON c.code=v.category JOIN units u ON u.code=v.unit
ON DUPLICATE KEY UPDATE name=VALUES(name),description=VALUES(description),category_id=VALUES(category_id),base_unit_id=VALUES(base_unit_id);
-- Least-privilege role grants. Service-level ownership checks are still required.
INSERT INTO role_permissions(role_id,permission_id)
SELECT r.id,p.id FROM roles r JOIN permissions p ON p.code IN ('commodity.read','price.read_public','report.create') WHERE r.code='public'
ON DUPLICATE KEY UPDATE role_id=VALUES(role_id);
INSERT INTO role_permissions(role_id,permission_id)
SELECT r.id,p.id FROM roles r JOIN permissions p ON p.code IN ('commodity.read','price.read_public','report.create','farmer.profile.manage','harvest.manage','sale.manage') WHERE r.code='farmer'
ON DUPLICATE KEY UPDATE role_id=VALUES(role_id);
INSERT INTO role_permissions(role_id,permission_id)
SELECT r.id,p.id FROM roles r JOIN permissions p ON p.code IN ('commodity.read','price.read_public','report.create') WHERE r.code='community_contributor'
ON DUPLICATE KEY UPDATE role_id=VALUES(role_id);
INSERT INTO role_permissions(role_id,permission_id)
SELECT r.id,p.id FROM roles r JOIN permissions p ON p.code IN ('commodity.read','price.read_public','report.review') WHERE r.code='verifier'
ON DUPLICATE KEY UPDATE role_id=VALUES(role_id);
INSERT INTO role_permissions(role_id,permission_id)
SELECT r.id,p.id FROM roles r JOIN permissions p ON p.code IN ('commodity.read','price.read_public','price.manage','commodity.manage','market.manage','price.create','price.update','report.review','source.manage','user.manage','audit.read') WHERE r.code='administrator'
ON DUPLICATE KEY UPDATE role_id=VALUES(role_id);
INSERT INTO role_permissions(role_id,permission_id)
SELECT r.id,p.id FROM roles r JOIN permissions p ON p.code IN ('commodity.read','price.read_public','price.manage','commodity.manage','market.manage','price.create','price.update','report.review','farmer.profile.manage','harvest.manage','sale.manage','source.manage','user.manage','audit.read','role.manage') WHERE r.code='super_administrator'
ON DUPLICATE KEY UPDATE role_id=VALUES(role_id);
