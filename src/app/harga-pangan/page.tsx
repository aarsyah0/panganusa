import { Brand, SiteHeader } from "@/components/navigation/site-header";
import type { Metadata } from "next";
import { io } from "next/cache";
import Link from "next/link";
import { ArrowUpRight, ChartNoAxesCombined, Info } from "lucide-react";
import { Suspense } from "react";
import { PriceExplorer } from "@/components/prices/price-explorer";
import { getBapanasPrices } from "@/lib/bapanas";

export const metadata: Metadata = { title: "Jelajahi Harga Pangan — PANGANUSA", description: "Cari dan bandingkan harga pangan bulanan tingkat konsumen dari Badan Pangan Nasional." };
export const instant = false;
export default function PriceExplorerPage(){
  return <><SiteHeader activeKey="prices"/><main className="explorer-page"><section className="explorer-hero"><div className="section-wrap"><div className="breadcrumbs"><Link href="/">Beranda</Link><span>/</span><span>Harga Pangan</span></div><p className="eyebrow"><span className="eyebrow-line"/>PUSAT INFORMASI HARGA PANGAN</p><div className="explorer-hero-grid"><div><h1>Temukan harga.<br/><em>Pahami konteksnya.</em></h1><p>Telusuri rata-rata harga bulanan tingkat konsumen yang dipublikasikan Badan Pangan Nasional per provinsi.</p></div><div className="explorer-snapshot"><div className="snapshot-icon"><ChartNoAxesCombined size={19}/></div><b>Harga konsumen per provinsi</b><span>Open Data Badan Pangan Nasional</span><small>PERIODE DATA TERBARU</small></div></div></div></section><Suspense fallback={<div className="explorer-alert section-wrap"><Info size={17}/><p><b>Memuat data harga.</b> Mengambil rilis terbuka Badan Pangan Nasional.</p></div>}><PriceData /></Suspense><section className="explorer-bottom"><div className="section-wrap"><div><p className="eyebrow"><span className="eyebrow-line"/>BACA DENGAN KONTEKS</p><h2>Harga berbeda,<br/><em>ceritanya juga berbeda.</em></h2><p>Angka merupakan rata-rata tingkat konsumen per provinsi dan dirilis bulanan. Data ini bukan harga transaksi individual maupun harga pasar harian.</p></div><Link className="button button-primary" href="/rantai-harga">Pelajari rantai harga <ArrowUpRight size={16}/></Link></div></section></main><footer className="explorer-footer"><div className="section-wrap"><Brand/><span>Informasi harga pangan dengan konteks dan transparansi.</span><Link href="/">Kembali ke beranda ↑</Link></div></footer></>;
}

async function PriceData(){
  await io();
  const { rows, error } = await getBapanasPrices();
  return <section className="section-wrap explorer-body" id="explorer">{error && <p className="data-load-error">Rilis terbuka Bapanas belum dapat dimuat. Coba muat ulang sebentar lagi.</p>}<PriceExplorer observations={rows}/></section>;
}
