"use client";

import { useMemo, useState } from "react";
import { MapPin, MoveUpRight } from "lucide-react";
import Link from "next/link";

type CommodityOption = { slug: string; name: string; unit: string };
type PricePoint = { slug: string; price: number; unit: string; province: string; observedAt: string };
type ProvincePath = { name: string; path: string };

const rupiah = (price: number) => `Rp${new Intl.NumberFormat("id-ID", { maximumFractionDigits: 0 }).format(price)}`;
const monthLabel = (value: string) => new Intl.DateTimeFormat("id-ID", { month: "long", year: "numeric", timeZone: "UTC" }).format(new Date(value + "T00:00:00Z"));
const palette = ["#e9eee3", "#d3dfc9", "#b4c9a8", "#8fae7c", "#648b5c", "#3e6b43", "#234f35"];

function normalizeProvince(name: string) {
  const normalized = name.toLocaleLowerCase("id-ID").normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/[^a-z0-9]+/g, " ").trim();
  if (["dki jakarta", "daerah khusus ibukota jakarta", "jakarta"].includes(normalized)) return "dki jakarta";
  if (["di yogyakarta", "daerah istimewa yogyakarta", "yogyakarta"].includes(normalized)) return "di yogyakarta";
  return normalized.replace(/^kepulauan /, "");
}

function colorFor(price: number, prices: number[]) {
  if (prices.length < 2) return palette[3];
  const low = Math.min(...prices);
  const high = Math.max(...prices);
  if (high === low) return palette[3];
  const index = Math.min(palette.length - 1, Math.floor(((price - low) / (high - low)) * palette.length));
  return palette[index];
}

export function PriceMap({ commodities, observations, provincePaths }: { commodities: CommodityOption[]; observations: PricePoint[]; provincePaths: ProvincePath[] }) {
  const [commoditySlug, setCommoditySlug] = useState(() => commodities.find((commodity) => commodity.name.toLocaleLowerCase("id-ID").startsWith("beras"))?.slug ?? commodities[0]?.slug ?? "");
  const [activeProvince, setActiveProvince] = useState("");
  const commodity = commodities.find((item) => item.slug === commoditySlug);
  const currentRows = useMemo(() => observations.filter((row) => row.slug === commoditySlug), [observations, commoditySlug]);
  const rowByProvince = useMemo(() => new Map(currentRows.map((row) => [normalizeProvince(row.province), row])), [currentRows]);
  const sortedRows = [...currentRows].sort((a, b) => a.price - b.price);
  const prices = currentRows.map((row) => row.price);
  const average = prices.length ? prices.reduce((sum, price) => sum + price, 0) / prices.length : null;
  const lowest = sortedRows[0];
  const highest = sortedRows.at(-1);
  const selectedMapName = activeProvince || (highest ? provincePaths.find(({ name }) => rowByProvince.has(normalizeProvince(name)))?.name ?? "" : "");
  const selectedRow = rowByProvince.get(normalizeProvince(selectedMapName));
  const mapFeatures = provincePaths.map((province) => ({ ...province, row: rowByProvince.get(normalizeProvince(province.name)) }));

  return <>
    <div className="price-map-controls">
      <label htmlFor="map-commodity">KOMODITAS</label>
      <select id="map-commodity" value={commoditySlug} onChange={(event) => { setCommoditySlug(event.target.value); setActiveProvince(""); }}>
        {commodities.map((item) => <option key={item.slug} value={item.slug}>{item.name}</option>)}
      </select>
      <span className="price-map-coverage">{currentRows.length} provinsi melaporkan</span>
    </div>
    {!currentRows.length ? <div className="price-map-empty"><MapPin size={21}/><b>Belum ada pengamatan untuk komoditas ini.</b><span>Pilih komoditas lain atau lihat tabel harga.</span><Link href="/harga-pangan">Buka harga pangan <MoveUpRight size={14}/></Link></div> : <>
      <div className="price-map-summary">
        <article><span>RATA-RATA WILAYAH</span><b>{rupiah(average ?? 0)}<small> / {commodity?.unit ?? "kg"}</small></b><small>{currentRows.length} provinsi dengan data</small></article>
        <article><span>TERENDAH</span><b>{lowest ? rupiah(lowest.price) : "—"}<small> / {lowest?.unit ?? commodity?.unit}</small></b><small>{lowest?.province ?? "Belum tersedia"}</small></article>
        <article><span>TERTINGGI</span><b>{highest ? rupiah(highest.price) : "—"}<small> / {highest?.unit ?? commodity?.unit}</small></b><small>{highest?.province ?? "Belum tersedia"}</small></article>
      </div>
      <div className="price-map-layout">
        <div className="price-map-canvas-wrap">
          <div className="price-map-canvas">
            <svg className="indonesia-province-map" viewBox="0 0 900 460" role="group" aria-label={`Peta harga ${commodity?.name ?? "pangan"} menurut provinsi`}>
              {mapFeatures.map(({ name, path, row }) => <path key={name} d={path} fill={row ? colorFor(row.price, prices) : "#f0f1ed"} className={`province-shape${selectedMapName === name ? " is-selected" : ""}${row ? " has-price" : " no-price"}`} role="button" tabIndex={0} aria-label={`${name}: ${row ? `${rupiah(row.price)} per ${row.unit}, periode ${monthLabel(row.observedAt)}` : "belum ada data"}`} onClick={() => setActiveProvince(name)} onKeyDown={(event) => { if (event.key === "Enter" || event.key === " ") { event.preventDefault(); setActiveProvince(name); } }}><title>{name}: {row ? `${rupiah(row.price)}/${row.unit} · ${monthLabel(row.observedAt)}` : "Belum ada data"}</title></path>)}
            </svg>
          </div>
          <div className="price-map-legend"><span>Lebih rendah</span><div aria-hidden="true">{palette.map((color) => <i key={color} style={{ backgroundColor: color }}/>)}</div><span>Lebih tinggi</span><span className="price-map-no-data"><i/>Belum ada data</span></div>
          <p className="price-map-instruction">Pilih bentuk provinsi pada peta atau daftar untuk melihat detail.</p>
        </div>
        <aside className="price-map-detail" aria-live="polite">
          <p className="mini-label">DETAIL WILAYAH</p>
          <label htmlFor="map-province">Pilih provinsi</label>
          <select id="map-province" value={selectedMapName} onChange={(event) => setActiveProvince(event.target.value)}>{provincePaths.map(({ name }) => <option key={name} value={name}>{name}</option>)}</select>
          {selectedRow ? <div className="price-map-selected"><span>HARGA RATA-RATA</span><b>{rupiah(selectedRow.price)}<small> / {selectedRow.unit}</small></b><p>Periode {monthLabel(selectedRow.observedAt)}</p><Link href={`/komoditas/${commoditySlug}`}>Lihat tren {commodity?.name} <MoveUpRight size={14}/></Link></div> : <div className="price-map-selected price-map-selected-empty"><MapPin size={20}/><b>Data belum tersedia</b><p>Belum ada publikasi {commodity?.name ?? "komoditas ini"} untuk provinsi tersebut.</p></div>}
          <div className="price-map-rank"><h3>Urutan harga</h3>{sortedRows.slice(0, 5).map((row, index) => <button type="button" key={row.province} onClick={() => setActiveProvince(provincePaths.find(({ name }) => normalizeProvince(name) === normalizeProvince(row.province))?.name ?? row.province)}><span>{String(index + 1).padStart(2, "0")}</span><b>{row.province}</b><strong>{rupiah(row.price)}</strong></button>)}{sortedRows.length > 5 && <span className="price-map-more">Menampilkan 5 harga terendah dari {sortedRows.length} provinsi</span>}</div>
        </aside>
      </div>
    </>}
  </>;
}
