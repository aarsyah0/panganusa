INSERT INTO permissions(code,description) VALUES
('commodity.manage','Membuat dan mengubah komoditas'),
('market.manage','Membuat dan mengubah pasar'),
('price.create','Membuat observation harga'),
('price.update','Memperbarui lifecycle observation harga'),
('farmer.profile.manage','Mengelola profil petani sendiri'),
('harvest.manage','Mengelola panen sendiri'),
('sale.manage','Mengelola penjualan sendiri'),
('report.create','Mengirim laporan komunitas')
ON DUPLICATE KEY UPDATE description=VALUES(description);
INSERT INTO data_sources(code,name,source_type,description,collection_method,is_active)
VALUES ('community-submitted','Laporan komunitas','community','Harga yang dilaporkan pengguna; bukan otomatis transaksi terverifikasi.','user_submission',TRUE)
ON DUPLICATE KEY UPDATE name=VALUES(name),description=VALUES(description),collection_method=VALUES(collection_method),is_active=TRUE;
INSERT INTO role_permissions(role_id,permission_id)
SELECT r.id,p.id FROM roles r JOIN permissions p ON p.code='report.create' WHERE r.code='public'
ON DUPLICATE KEY UPDATE role_id=VALUES(role_id);
INSERT INTO role_permissions(role_id,permission_id)
SELECT r.id,p.id FROM roles r JOIN permissions p ON p.code IN ('commodity.manage','market.manage','price.manage','price.create','price.update','report.review','source.manage','user.manage','audit.read') WHERE r.code IN ('administrator','super_administrator')
ON DUPLICATE KEY UPDATE role_id=VALUES(role_id);
INSERT INTO role_permissions(role_id,permission_id)
SELECT r.id,p.id FROM roles r JOIN permissions p ON p.code IN ('role.manage','commodity.manage','market.manage','price.manage','price.create','price.update','report.review','source.manage','user.manage','audit.read') WHERE r.code='super_administrator'
ON DUPLICATE KEY UPDATE role_id=VALUES(role_id);
