# Relasi dan integritas

- Account-role dan role-permission many-to-many memakai PK gabungan agar grant duplikat tertolak.
- Region adalah adjacency list; market berada pada region. Untuk query ancestor berulang atau statistik skala besar, evaluasi closure table setelah profil query nyata.
- Commodity memiliki tepat satu kategori dan base unit; observation menyimpan unit aktual eksplisit untuk menjaga arti historis.
- Observation wajib sumber dan waktu, market optional untuk survey tanpa pasar bernama. Submitted-by optional untuk data import; tidak ada source kredibilitas otomatis dari status verification.
- Farmer one-to-one dengan user; `is_public=FALSE` default. Farmer commodity many-to-many.
- Harvest independen dari penjualan. Sale wajib seller, quantity, unit price, commodity, region, transaction time; harvest/buyer/market optional. `total_amount` generated dari quantity × unit_price.
- Report dapat anonim (reporter nullable), wajib commodity, region, waktu, harga, unit, market level. `resulting_observation_id` unique nullable mencegah pemrosesan approval berulang. Review event merekam setiap transisi.
- Verification record menunjuk tepat satu target (observation XOR sale); CHECK memastikan salah satu terisi. Status disesuaikan target: `verified_observation` atau `verified_transaction`.
- Attachment menyimpan metadata dan storage key, bukan binary. Relasi evidence khusus mencegah polymorphic FK.
- Audit log memakai entity type/id untuk fleksibilitas pencarian; tidak polymorphic FK sehingga audit tetap merujuk catatan yang mungkin di-soft-delete. Tabel append-only lewat privilege DB.

Hard delete dibatasi untuk data operasional dengan RESTRICT. Soft delete tersedia di users/farmers/commodities/price records yang perlu dipensiunkan; referensi yang telah digunakan jangan dihapus.
