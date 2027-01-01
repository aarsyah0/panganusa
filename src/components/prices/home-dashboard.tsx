"use client";

import type { BapanasCommodity } from "@/lib/bapanas";
import { ArrowDownRight, ArrowRight, ArrowUpRight, ChartNoAxesCombined } from "lucide-react";
import Link from "next/link";
import { useMemo, useState } from "react";
import { CartesianGrid, Line, LineChart, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { FoodPhoto } from "@/components/prices/food-photo";

const rupiah = (value: number) => "Rp" + new Intl.NumberFormat("id-ID", { maximumFractionDigits: 0 }).format(value);
const percent = (value: number) => (value === 0 ? "±" : value > 0 ? "+" : "−") + Math.abs(value).toFixed(1).replace(".", ",") + "%";
function dayLabel(value: string) {
  return new Intl.DateTimeFormat("id-ID", { month: "short", year: "numeric", timeZone: "UTC" }).format(new Date(value + "T00:00:00Z"));
}

function Change({ value }: { value: number | null }) {
  if (value === null) return <span className="home-change neutral">Belum ada pembanding</span>;
  const Icon = value > 0 ? ArrowUpRight : value < 0 ? ArrowDownRight : ArrowRight;
  return <span className={"home-change " + (value > 0 ? "up" : value < 0 ? "down" : "neutral")}><Icon size={14}/>{percent(value)}</span>;
}

export function HomeDashboard({ commodities }: { commodities: BapanasCommodity[] }) {
  const [selectedSlug, setSelectedSlug] = useState(commodities[0]?.slug ?? "");
  const selected = commodities.find((item) => item.slug === selectedSlug) ?? commodities[0];
  const movers = useMemo(() => commodities.filter((item) => item.changePercent !== null).sort((a, b) => (b.changePercent ?? 0) - (a.changePercent ?? 0)), [commodities]);
  const displayedMovers = [...movers.filter((item) => (item.changePercent ?? 0) > 0).slice(0, 2), ...movers.filter((item) => (item.changePercent ?? 0) < 0).slice(-2).reverse()];

  return <>
    <div className="home-stat-grid">
      <article><span>HARGA TERBARU</span><b>{selected ? rupiah(selected.averagePrice) : "—"}</b><small>Rata-rata provinsi · {selected?.unit ?? ""}</small></article>
      <article><span>PERUBAHAN</span><b>{selected?.changePercent === null || !selected ? "—" : percent(selected.changePercent)}</b><small>Dibanding pengamatan sebelumnya</small></article>
      <article><span>RENTANG ANTARPROVINSI</span><b>{selected ? rupiah(selected.maximumPrice - selected.minimumPrice) : "—"}</b><small>{selected?.provinceCount ?? 0} provinsi melapor</small></article>
      <article><span>PERIODE DATA</span><b>{selected ? dayLabel(selected.latestDate) : "—"}</b><small>Rilis Bapanas terbaru terbuka</small></article>
    </div>
    <div className="home-dashboard-grid">
      <section className="home-chart-card">
        <div className="home-chart-heading"><div><span className="mini-label"><ChartNoAxesCombined size={14}/> TREN HARGA NASIONAL</span><h3>{selected?.name ?? "Tren harga pangan"}</h3></div><label>Komoditas<select value={selectedSlug} onChange={(event) => setSelectedSlug(event.target.value)}>{commodities.map((item) => <option key={item.slug} value={item.slug}>{item.name}</option>)}</select></label></div>
        {selected && selected.trend.length > 1 ? <div className="home-chart-wrap"><ResponsiveContainer width="100%" height="100%"><LineChart data={selected.trend} margin={{ top: 12, right: 15, bottom: 2, left: 5 }}><CartesianGrid stroke="#e8ede5" vertical={false}/><XAxis dataKey="date" tickFormatter={dayLabel} tick={{ fontSize: 10, fill: "#778277" }} axisLine={false} tickLine={false}/><YAxis tickFormatter={(value) => Math.round(Number(value) / 1000) + " rb"} tick={{ fontSize: 9, fill: "#778277" }} axisLine={false} tickLine={false} width={42} domain={["auto", "auto"]}/><Tooltip labelFormatter={(label) => dayLabel(String(label))} formatter={(value) => [rupiah(Number(value)) + " / " + selected.unit, "Rata-rata provinsi"]} contentStyle={{ fontSize: 11, border: "1px solid #e0e6dc", borderRadius: 0 }}/><Line type="monotone" dataKey="averagePrice" stroke="#287b50" strokeWidth={2.5} dot={{ r: 3, fill: "#287b50" }} activeDot={{ r: 5 }}/></LineChart></ResponsiveContainer></div> : <div className="home-chart-empty">Belum cukup pengamatan untuk membentuk tren.</div>}
        <div className="home-chart-foot"><span>Rata-rata lintas provinsi yang memiliki data pada periode tersebut</span><span>{selected?.trend.length ?? 0} bulan</span></div>
      </section>
      <section className="home-region-card"><div className="home-region-heading"><span className="mini-label">SEBARAN PROVINSI</span><h3>{selected?.name ?? "Harga pangan"}</h3></div>{selected ? <><div className="region-range-bar"><span/></div><div className="region-extremes"><article><small>TERENDAH</small><b>{rupiah(selected.minimumPrice)}</b><span>{selected.lowProvince}</span></article><article><small>TERTINGGI</small><b>{rupiah(selected.maximumPrice)}</b><span>{selected.highProvince}</span></article></div><div className="region-gap"><span>Selisih harga</span><b>{rupiah(selected.maximumPrice - selected.minimumPrice)} / {selected.unit}</b></div></> : <p>Data wilayah belum tersedia.</p>}<Link className="underlined-link" href="/harga-pangan">Bandingkan provinsi <ArrowRight size={15}/></Link></section>
    </div>
    <section className="home-movers-section"><div className="home-section-heading"><div><span className="mini-label">PERUBAHAN TERBARU</span><h3>Komoditas yang bergerak</h3></div><span>Dibanding rilis Bapanas sebelumnya</span></div>{displayedMovers.length ? <div className="home-movers">{displayedMovers.map((item) => <Link className="home-mover" key={item.slug} href={"/komoditas/" + item.slug}><FoodPhoto name={item.name}/><span><b>{item.name}</b><small>{rupiah(item.averagePrice)} / {item.unit}</small></span><Change value={item.changePercent}/></Link>)}</div> : <div className="home-chart-empty">Belum tersedia perubahan dari dua rilis bulanan.</div>}</section>
  </>;
}
