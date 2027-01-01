# Validasi rancangan dan penerapan lokal

- Audit frontend dilakukan pada skill, App Router, types, mocks, dashboard/route, explorer, scripts dan konfigurasi. Tidak ada schema atau backend sebelumnya; frontend tidak diubah.
- Target yang dikonfirmasi dari server aktif: XAMPP MariaDB 10.4.28, `utf8mb4`, server default collation `utf8mb4_general_ci`.
- Sepuluh migration diterapkan berurutan pada database baru/kosong `panganusa_dev`. Semua selesai tanpa error.
- Seed reference diterapkan terpisah; query verifikasi menunjukkan roles 6, permissions 12, units 6, commodities 12, statuses 23.
- Pemeriksaan metadata setelah migrasi: 28 base tables, 55 foreign keys; table collation `utf8mb4_unicode_ci`.
- Pemeriksaan statis juga memastikan 10 migration berurutan, nama tabel tidak duplikat, semua tabel target FK ada, schema snapshot memuat semua migration.
- Harga disimpan DECIMAL; observation dipisah dari transaction; generated transaction total; uniqueness hasil laporan; verification target XOR; evidence berelasi spesifik; audit append-oriented.
- Tidak ada harga atau kode region resmi palsu yang di-seed. `development_data.sql` tetap terpisah dan belum diterapkan; ia hanya menambahkan source placeholder demo jika dibutuhkan.
- Migration diterapkan manual via XAMPP client, bukan SQLx CLI; metadata/checksum `_sqlx_migrations` belum dibuat. Sebelum SQLx memakai DB ini, backend perlu baseline adoption/reconciliation yang benar. Jangan menjalankan SQLx CLI langsung terhadap database manual tersebut.
- Belum dilakukan uji CRUD/FK violation/transaction rollback pada data domain. Migrasi aktual berjalan, tetapi SQL integration tests tersebut tetap disarankan saat backend foundation tersedia.


## Backend foundation update

Backend SQLx foundation memverifikasi koneksi TCP ke target yang sama dengan `SELECT 1`; manual Phase 2 migrations tetap tidak memiliki SQLx checksum ledger dan startup tidak menjalankan migration.
