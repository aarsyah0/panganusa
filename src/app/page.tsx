import { FoodPhoto } from "@/components/prices/food-photo";
import { HomeDashboard } from "@/components/prices/home-dashboard";
import { Brand, SiteHeader } from "@/components/navigation/site-header";
import { getBapanasDashboard } from "@/lib/bapanas";
import { ArrowRight, ArrowUpRight, Info, Sprout } from "lucide-react";
import { io } from "next/cache";
import type { Metadata } from "next";
import Link from "next/link";
import { Suspense } from "react";

export const metadata: Metadata = {
  title: "PANGANUSA — Harga Pangan Indonesia",
  description: "Pantau tren dan perbandingan harga pangan dari Badan Pangan Nasional.",
};
export const instant = false;

export default function Home() {
  return <>
    <SiteHeader activeKey="home"/>
    <main>
      <section className="home-hero"><div className="section-wrap home-hero-inner"><div className="home-hero-copy"><p className="eyebrow"><span className="eyebrow-line"/>BADAN PANGAN NASIONAL</p><h1>Harga pangan lebih terbuka,<br/><em>di tiap wilayah.</em></h1><p>Tren bulanan dan perbandingan harga tingkat konsumen antarprovinsi.</p><div className="home-hero-actions"><Link className="button button-primary" href="/harga-pangan">Jelajahi harga <ArrowRight size={16}/></Link><span>Data pemerintah · tingkat provinsi</span></div></div><div className="home-hero-image" role="img" aria-label="Hasil pangan segar di pasar"><span>HARGA PANGAN INDONESIA</span></div></div></section>
      <Suspense fallback={<div className="section-wrap home-data-loading">Memuat publikasi harga Bapanas…</div>}><HomeData/></Suspense>
      <section className="home-journey"><div className="section-wrap home-journey-heading"><p className="eyebrow"><span className="eyebrow-line"/>DARI LAHAN KE PASAR</p><h2>Perjalanan pangan,<br/><em>satu harga di tiap tahap.</em></h2><Link className="underlined-link" href="/rantai-harga">Lihat informasi rantai harga <ArrowRight size={15}/></Link></div><div className="home-journey-grid"><article><div className="journey-photo journey-land"/><span>01 · LAHAN</span><b>Tempat pangan tumbuh</b></article><article><div className="journey-photo journey-harvest"/><span>02 · PANEN</span><b>Hasil kerja para petani</b></article><article><div className="journey-photo journey-market"/><span>03 · PASAR</span><b>Harga yang dipantau Bapanas</b></article></div></section>
      <section className="home-farmer-note" id="tentang"><div className="section-wrap"><span className="farmer-note-icon"><Sprout size={20}/></span><div><p className="mini-label">LANGKAH SELANJUTNYA</p><h2>Data harga petani akan melengkapi pantauan pasar.</h2><p>Saat data petani tersedia, kita bisa membandingkan harga di tingkat produsen dan konsumen.</p></div><Link className="button button-primary" href="/petani">Ruang petani <ArrowUpRight size={15}/></Link></div></section>
    </main>
    <footer className="site-footer home-footer"><div className="section-wrap"><Brand/><span>Harga pemerintah · Badan Pangan Nasional</span><Link href="/harga-pangan">Semua data harga <ArrowUpRight size={14}/></Link></div></footer>
  </>;
}

async function HomeData() {
  await io();
  const data = await getBapanasDashboard();
  const topCommodities = data.commodities.slice(0, 8);
  return <section className="home-data-section section-wrap" id="harga">
    <div className="home-data-heading"><div><p className="eyebrow"><span className="eyebrow-line"/>PANTAUAN PEMERINTAH</p><h2>Informasi harga<br/><em>yang bisa dibandingkan.</em></h2></div><div className="home-source-badge"><span className="source-live-dot"/><span><b>Badan Pangan Nasional</b><small>Konsumen · tingkat provinsi · bulanan</small></span></div></div>
    {data.error ? <div className="home-data-error"><Info size={19}/><b>Data Bapanas belum dapat dimuat.</b><span>Coba muat ulang halaman sebentar lagi.</span></div> : <>
      <div className="home-stat-bar"><article><span>PROVINSI</span><b>{data.regionCount}</b><small>Wilayah dengan data</small></article><article><span>KOMODITAS</span><b>{data.commodities.length}</b><small>Jenis harga tersedia</small></article><article><span>OBSERVASI</span><b>{data.rows.length}</b><small>Komoditas × provinsi · 12 bulan</small></article><article><span>PERIODE DATA</span><b>{data.latestDate.slice(0, 7)}</b><small>Rilis Bapanas terbaru terbuka</small></article></div>
      <HomeDashboard commodities={data.commodities}/>
      <section className="home-commodities"><div className="home-section-heading"><div><span className="mini-label">RINGKASAN KOMODITAS</span><h3>Harga rata-rata antarprovinsi</h3></div><Link className="underlined-link" href="/harga-pangan">Buka tabel lengkap <ArrowRight size={14}/></Link></div><div className="home-commodity-grid">{topCommodities.map((item) => <Link className="home-commodity-card" href={"/komoditas/" + item.slug} key={item.slug}><FoodPhoto name={item.name}/><span><small>{item.category}</small><b>{item.name}</b><strong>Rp{new Intl.NumberFormat("id-ID").format(item.averagePrice)}<small> / {item.unit}</small></strong><em>{item.latestDate.slice(0, 7)} · {item.provinceCount} provinsi</em></span></Link>)}</div></section>
      <div className="home-source-foot"><span>Sumber: Open Data Badan Pangan Nasional</span><span>Harga rata-rata bulanan tingkat konsumen per provinsi.</span></div>
    </>}
  </section>;
}
