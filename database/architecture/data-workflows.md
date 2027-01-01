# Workflow data

## A. Official/reference source collection

`data_sources → price_import_batches → price_observations → verification_records → publication_state`. Importer memvalidasi idempotency berdasarkan `(source_id,batch_key)` dan idempotency key sumber eksternal yang perlu ditambahkan jika provider memilikinya. Validasi commodity/region/unit/market-level, waktu, harga dan source sebelum insert. Status verifikasi tidak sama dengan publication; reviewer memutuskan publikasi terpisah. Tidak ada seed official price tanpa bukti/source/license.

## B. Community report

User optional → `community_reports(pending)` → `community_report_evidence` → `community_report_reviews(under_review)` → decision. Pada approval, dalam satu SQL transaction lock report (`SELECT ... FOR UPDATE`), pastikan status belum approved dan `resulting_observation_id IS NULL`, insert `price_observations` dengan source community, observation kind reported, verification belum otomatis verified jika review hanya administrasi; insert review record dan set resulting ID/status. Unique FK mencegah pemrosesan ulang. Jika duplicate request, kembalikan report yang sudah diproses. Reject/needs correction menyimpan alasan reviewer. “Approved” berarti laporan lolos prosedur, bukan membuktikan transaksi.

## C. Harvest

Farmer → `harvests(planned/in_progress/harvested/completed/cancelled)`. Ownership, quantity ≥0, commodity/unit/region validasi server. Tidak membuat sale/observation otomatis; update status dan audit dalam transaksi.

## D. Farmer sale

Farmer → optional harvest → `sales_transactions(recorded)` → optional attachment/evidence → `verification_records`. Validasi ownership farmer dan harvest, commodity/quantity/unit, hitung total lewat generated column. Jangan wajibkan buyer. Private by default. Status verified_transaction hanya setelah proses dan bukti yang ditetapkan kebijakan; terpisah dari observation.

## E. Verification

Target row → reviewer authorization → review evidence → insert append-only `verification_records` (tepat satu target) → update target verification state + audit event dalam transaksi. Method, target, actor, timestamp, evidence dan keputusan dapat ditelusuri.

## F. Administration/audit

Admin request → authorize + validate → transaction mutation → append `audit_logs` sebelum commit. `entity_type/id` mendukung lintas tabel; FK sengaja tidak polymorphic. Actor nullable jika akun kemudian dianonimkan. Audit insert dilakukan melalui service khusus dan role DB runtime tidak dapat update/delete.
