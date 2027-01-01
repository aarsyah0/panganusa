# Blueprint arsitektur

## Prinsip

1. Price observation, official reference, asking price, farmer report, dan sales transaction adalah fakta berbeda. Observation bukan transaksi.
2. Identitas pengguna terpisah dari farmer profile. Detail farmer dan catatan penjualan privat secara default.
3. Setiap observation merujuk satu commodity, wilayah, sumber, waktu, unit, market level, jenis harga, status verifikasi dan publikasi.
4. Community report menjadi sumber calon observation. Persetujuan tidak membuktikan transaksi; relasi `resulting_observation_id` unik mencegah satu report menghasilkan observation ganda.
5. Verifikasi tercatat sebagai append-only `verification_records`; review report memiliki sejarah append-only sendiri.
6. Riwayat harga memakai `price_observations` sebagai sumber kebenaran. Agregasi belum dibuat karena volume belum diketahui; kelak materialisasi harian harus menyimpan periode, metode, sampel, waktu kalkulasi serta versi/invalidasi.
7. Harga memakai `DECIMAL(15,2)` IDR, kuantitas `DECIMAL(15,3)`. Tidak ada floating point untuk nilai uang.
8. Regions memakai parent adjacency list, level bertipe kode dan official code nullable. Import kode wilayah hanya dari dataset resmi yang dipilih dan didokumentasikan.

## Domain dan tabel (28 tabel)

Identity: `users`, `roles`, `permissions`, `user_roles`, `role_permissions`.
Referensi: `units`, `commodity_categories`, `commodities`, `market_levels`, `market_types`.
Lokasi/data: `regions`, `markets`, `data_sources`, `price_import_batches`, `price_observations`.
Petani: `farmers`, `farmer_commodities`, `harvests`.
Transaksi/bukti: `sales_transactions`, `file_attachments`, `sales_evidence`.
Laporan/verifikasi/audit: `community_reports`, `community_report_evidence`, `community_report_reviews`, `verification_records`, `verification_attachments`, `audit_logs`.

## Catatan frontend audit

Frontend mempunyai commodity (`id/slug/name/category/unit/grade/description`), observations (`price`, region/market, market level, source, waktu, verification), farmer profile, harvest, sales, reports, data source, dan audit activity. Mock records belum punya stable numeric ID, kategori/unit normalisasi, currency, timezone, provenance policy, publication lifecycle, evidence persistence, review event history, real user identity, official region code, atau transaksi yang diverifikasi. Tanggal/string fixture dan prices tidak boleh dimigrasikan otomatis sebagai data operasional. Status observasi frontend “terverifikasi/belum-terverifikasi” perlu dipetakan ke `verification_state` dan terpisah dari `publication_state`.

## Hal yang belum diasumsikan

Tidak ada buyer wajib, transaksi tidak otomatis menghasilkan price observation, stage price chain tidak dihubungkan sebagai satu batch fisik, kredibilitas source tidak setara dengan validasi observation, serta tidak ada harga resmi yang di-seed sebelum sumber dan lisensi dipastikan.

## Privilege and deletion decisions

User deletion is soft (`deleted_at`) and user-role rows cascade only when an account is physically purged under an approved retention process. Harvest/sale/report/observation and audit history use RESTRICT for referential stability; attachments can only be detached via relationship operations and are not physically deleted by record deletion. Junctions cascade only on parent deletion where parent itself is safe to delete. IDs are `BIGINT UNSIGNED` for operational entities and `SMALLINT UNSIGNED` for bounded reference vocabularies. Name changes do not mutate stable slug/code identities without an explicit migration.

`updated_at` is present for mutable aggregate roots. Append-only review, verification, import, and audit events intentionally do not use routine update semantics. `DATETIME(6)` is used over session-dependent TIMESTAMP behavior for a clear UTC application contract.
