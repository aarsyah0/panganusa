import { Brand, SiteHeader } from "@/components/navigation/site-header";
import type { Metadata } from "next";
import { io } from "next/cache";
import Link from "next/link";
import { ArrowUpRight, ChartNoAxesCombined, Info } from "lucide-react";
import { Suspense } from "react";
import { PriceExplorer } from "@/components/prices/price-explorer";
import { getPihpsPrices } from "@/lib/pihps";

export const metadata: Metadata = { title: "Jelajahi Harga Pangan — PANGANUSA", description: "Cari, bandingkan, dan pahami referensi harga pangan berdasarkan komoditas, pasar, wilayah, dan waktu pengamatan." };
export const instant = false;
export default function PriceExplorerPage(){
  return <><SiteHeader activeKey="prices"/><main className="explorer-page"><section className="explorer-hero"><div className="section-wrap"><div className="breadcrumbs"><Link href="/">Beranda</Link><span>/</span><span>Harga Pangan</span></div><p className="eyebrow"><span className="eyebrow-line"/>PUSAT INFORMASI HARGA PANGAN</p><div className="explorer-hero-grid"><div><h1>Temukan harga.<br/><em>Pahami konteksnya.</em></h1><p>Telusuri observasi harga yang telah dipublikasikan, beserta wilayah, sumber, waktu, dan status verifikasi.</p></div><div className="explorer-snapshot"><div className="snapshot-icon"><ChartNoAxesCombined size={19}/></div><b>Harga PIHPS per provinsi</b><span>Data Bank Indonesia · PIHPS Nasional</span><small>TANGGAL OBSERVASI TERBARU</small></div></div></div></section><Suspense fallback={<div className="explorer-alert section-wrap"><Info size={17}/><p><b>Memuat data harga.</b> Mengambil publikasi terbaru PIHPS Bank Indonesia.</p></div>}><PriceData /></Suspense><section className="explorer-bottom"><div className="section-wrap"><div><p className="eyebrow"><span className="eyebrow-line"/>BACA DENGAN KONTEKS</p><h2>Harga berbeda,<br/><em>ceritanya juga berbeda.</em></h2><p>Perbedaan harga antarwilayah dapat dipengaruhi mutu, waktu pengamatan, ongkos angkut, dan kondisi pasar. Bandingkan data dengan karakteristik yang setara.</p></div><Link className="button button-primary" href="/rantai-harga">Pelajari rantai harga <ArrowUpRight size={16}/></Link></div></section></main><footer className="explorer-footer"><div className="section-wrap"><Brand/><span>Informasi harga pangan dengan konteks dan transparansi.</span><Link href="/">Kembali ke beranda ↑</Link></div></footer></>;
}

async function PriceData(){
  await io();
  const { rows, error } = await getPihpsPrices();
  return <section className="section-wrap explorer-body" id="explorer">{error && <p className="data-load-error">Data PIHPS belum tersedia. Coba muat ulang sebentar lagi.</p>}<PriceExplorer observations={rows}/></section>;
}
