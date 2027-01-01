import { Brand, SiteHeader } from "@/components/navigation/site-header";
import { PriceMap } from "@/components/prices/price-map";
import { getPihpsDashboard } from "@/lib/pihps";
import { getIndonesiaProvincePaths } from "@/lib/indonesia-map";
import { Info } from "lucide-react";
import { io } from "next/cache";
import type { Metadata } from "next";
import Link from "next/link";
import { Suspense } from "react";

export const metadata: Metadata = {
  title: "Peta Harga Pangan — PANGANUSA",
  description: "Bandingkan harga pangan antarprovinsi dari publikasi PIHPS Bank Indonesia.",
};
export const instant = false;

export default function PriceMapPage() {
  return <>
    <SiteHeader activeKey="map"/>
    <main className="price-map-page">
      <section className="price-map-hero"><div className="section-wrap"><div className="breadcrumbs"><Link href="/">Beranda</Link><span>/</span><span>Peta Harga</span></div><p className="eyebrow"><span className="eyebrow-line"/>PANTAUAN HARGA ANTARWILAYAH</p><h1>Harga pangan,<br/><em>dalam satu peta.</em></h1><p>Pilih komoditas dan wilayah untuk melihat perbandingan harga rata-rata pasar tradisional yang dipublikasikan PIHPS Bank Indonesia.</p></div></section>
      <Suspense fallback={<div className="section-wrap price-map-loading">Memuat peta dan publikasi harga PIHPS…</div>}><MapData/></Suspense>
      <section className="price-map-note section-wrap"><Info size={18}/><p>Angka pada peta adalah harga rata-rata tingkat provinsi, bukan harga transaksi individual. Perbedaan tanggal pengamatan dan jumlah wilayah pelapor dapat memengaruhi perbandingan.</p></section>
    </main>
    <footer className="explorer-footer"><div className="section-wrap"><Brand/><span>Data harga: PIHPS Bank Indonesia · batas wilayah: BIG</span><Link href="/harga-pangan">Buka tabel harga ↑</Link></div></footer>
  </>;
}

async function MapData() {
  await io();
  const [data, provincePaths] = await Promise.all([getPihpsDashboard(), Promise.resolve(getIndonesiaProvincePaths())]);
  if (data.error) return <section className="section-wrap price-map-error"><Info size={20}/><div><b>Data PIHPS belum dapat dimuat.</b><p>Coba muat ulang halaman sebentar lagi.</p></div></section>;
  return <section className="section-wrap price-map-content"><PriceMap commodities={data.commodities.map(({ slug, name, unit }) => ({ slug, name, unit }))} observations={data.rows.map(({ slug, price, unit, province, observedAt }) => ({ slug, price, unit, province, observedAt }))} provincePaths={provincePaths}/><p className="price-map-source">Sumber harga: PIHPS Bank Indonesia · Pasar tradisional · Tingkat provinsi · Pengamatan terbaru yang tersedia: {data.latestDate}</p></section>;
}
