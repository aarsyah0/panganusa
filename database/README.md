# PANGANUSA V1 — Database

Rancangan database PANGANUSA untuk backend Rust/Axum/Tokio/SQLx; target operasional MySQL 8 dan sudah disesuaikan agar migration dapat diterapkan pada XAMPP MariaDB 10.4.28. Artefak ini tidak mengubah frontend dan belum menerapkan database atau backend.

## Isi

- `schema/panganusa_schema.sql` — snapshot schema, gabungan migration berurutan.
- `migrations/` — migration SQLx-compatible, jalankan berdasarkan urutan timestamp.
- `seeds/reference_data.sql` — role, permission, unit, kategori, tingkat dan jenis pasar.
- `seeds/development_data.sql` — sumber fixture demo saja; tidak menyisipkan harga, akun, atau kode wilayah palsu.
- `architecture/` — blueprint, ERD, kamus data, relasi, indeks/query, keamanan, workflow, mapping SQLx, validasi.

## Prasyarat dan penerapan

Migration memakai InnoDB, utf8mb4 dan collation `utf8mb4_unicode_ci` agar cocok dengan XAMPP MariaDB 10.4.28 serta MySQL 8. CHECK constraints didukung MariaDB 10.4. Buat database development terpisah. Di XAMPP, jalankan berurutan melalui client MariaDB atau phpMyAdmin; untuk backend gunakan SQLx CLI:

```sh
sqlx migrate run --source database/migrations
```

SQLx CLI belum menjadi dependency proyek ini. Migration SQL kompatibel dengan SQLx, tetapi penerapan manual lewat mysql client tidak mencatat checksum ke tabel `_sqlx_migrations`; gunakan SQLx CLI untuk deployment backend atau tandai baseline dengan checksum SQLx yang valid. Jangan menjalankan migration terhadap database yang tidak dikenal. Snapshot schema dibuat untuk inspeksi, bukan dijalankan bersamaan dengan migration.

Timezone aplikasi: simpan `DATETIME(6)` sebagai UTC; backend harus mengubah waktu pengguna Asia/Jakarta, Asia/Makassar, atau Asia/Jayapura ke UTC sebelum insert dan mengonversi saat respons. MySQL `DATETIME` tidak menyimpan zona waktu. Harga menggunakan IDR dan `DECIMAL`, bukan FLOAT. Gunakan transaksi SQL untuk alur approval laporan dan pembuatan observation.

## Validasi

Migration diterapkan pada XAMPP MariaDB 10.4.28 ke `panganusa_dev`; hasil dan hitungan tabel/FK dicatat di bawah.

## Hasil penerapan lokal XAMPP

Pada 2026-12-23, migration 001–010 berhasil diterapkan manual ke database development kosong `panganusa_dev` pada XAMPP MariaDB 10.4.28. Seed `reference_data.sql` juga diterapkan. Verifikasi server menunjukkan 28 tabel, 55 foreign keys, 6 roles, 12 permissions, 6 units, 12 commodities, dan 23 reference status rows. Database default collation server adalah `utf8mb4_general_ci`; tabel schema menggunakan `utf8mb4_unicode_ci`.

Migration dijalankan via client MariaDB secara berurutan, bukan SQLx CLI. Karena itu database belum memiliki checksum history SQLx `_sqlx_migrations`; sebelum menggunakan `sqlx migrate run` terhadap database ini, backend perlu mengadopsi baseline secara terkontrol (mencatat migration/checksum yang tepat atau rebuild database dev kosong lewat SQLx). Jangan jalankan migration SQLx langsung pada schema yang sudah diterapkan manual.
