# Security, privasi, dan permission matrix

## Prinsip operasional

- Simpan `password_hash` Argon2id atau bcrypt kuat dari backend Rust; tidak ada plaintext/secret DB.
- Aplikasi menggunakan akun DB berhak minimum; migrator terpisah dari runtime. Runtime tidak diberi UPDATE/DELETE pada `audit_logs`; gunakan INSERT only untuk audit.
- Semua query memakai parameter SQLx, transaksi untuk approval/publish, ownership check di service dan authorization per record.
- Farmer profile private default. Buyer, seller, alamat rinci, evidence key, catatan transaksi, email/telepon jangan masuk endpoint publik.
- Attachment dibatasi MIME dan ukuran di backend, dipindai, storage private, akses lewat authorization/short-lived signed URL. Database hanya metadata/storage key.
- Retensi dan penghapusan mengikuti kebijakan legal/consent; audit append-only, identitas dapat dianonimkan sesuai kebijakan tanpa menghapus jejak integritas yang diwajibkan.
- `trust_class` mengklasifikasikan source bila kebijakan ditetapkan, tidak menggantikan verification per-record.
- FK RESTRICT melindungi referensi; soft delete untuk data operasional. JSON bukan penyimpanan utama data relasional.

## Matrix (operasi yang disarankan)

| Izin | Publik | Petani | Kontributor | Verifikator | Admin | Super admin |
|---|---:|---:|---:|---:|---:|---:|
| Baca komoditas/harga published | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Kirim report sendiri | — | ✓ | ✓ | — | — | — |
| Baca/edit farmer profile sendiri | — | ✓ | — | sesuai penugasan | sesuai alasan | ✓ |
| CRUD harvest/sale milik sendiri | — | ✓ | — | — | terbatas/audit | ✓ |
| Review report/verification | — | — | — | ✓ | ✓ | ✓ |
| Publish/withdraw observation | — | — | — | usul | ✓ | ✓ |
| Kelola commodity/market/source | — | — | — | — | ✓ | ✓ |
| Kelola user dan roles | — | — | — | — | terbatas | ✓ |
| Baca audit | — | — | — | sesuai lingkup | ✓ | ✓ |
| Ubah/hapus audit | — | — | — | — | — | — |

Matrix adalah rekomendasi untuk backend; DB FK saja tidak mengimplementasikan authorization row-level. Admin tidak otomatis boleh membaca semua data sensitif transaksi tanpa kebutuhan dan audit.
