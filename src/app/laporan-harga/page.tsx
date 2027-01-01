import { SiteHeader } from "@/components/navigation/site-header";
import { ReportForm, ReportsList } from "@/components/modules/report-form";

export default function ReportingPage(){return <><SiteHeader activeKey="report"/><main>
            <section className="section-wrap report-page">
                <p className="eyebrow">
                    <span className="eyebrow-line"/>BERBAGI PENGAMATAN</p>
                    <h1>Bantu buka informasi<br/><em>harga di sekitar.</em></h1>
                    <p className="report-lede">Kirim catatan harga yang Anda amati. Laporan ditinjau sebelum dapat muncul sebagai observasi publik.</p>
                    <div className="module-demo-banner">Laporan komunitas adalah pengamatan pengguna, bukan bukti transaksi jual beli. Status dan sumber akan tetap melekat pada data yang dipublikasikan.</div>
                    <h2>Formulir laporan harga</h2>
                    <ReportForm/>
                    <h2>Laporan saya</h2>
                    <p className="report-lede">Masuk untuk melihat laporan dan status peninjauannya.</p>
                    <ReportsList/>
                </section>
            </main></>;
}
