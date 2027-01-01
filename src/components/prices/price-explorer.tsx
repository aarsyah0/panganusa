"use client";

import type { PriceObservation } from "@/types/price";
import { ArrowUpRight, ChevronLeft, ChevronRight, RotateCcw, Search } from "lucide-react";
import Link from "next/link";
import { useEffect, useMemo, useState } from "react";
import { FoodPhoto } from "@/components/prices/food-photo";

const rupiah = (value: number) => `Rp${new Intl.NumberFormat("id-ID").format(value)}`;
const pageSize = 12;
const monthLabel = (value: string) => new Intl.DateTimeFormat("id-ID", { month: "long", year: "numeric", timeZone: "UTC" }).format(new Date(value + "T00:00:00Z"));

export function PriceExplorer({ observations }: { observations: PriceObservation[] }) {
  const [query, setQuery] = useState("");
  const [category, setCategory] = useState("");
  const [province, setProvince] = useState("");
  const [page, setPage] = useState(1);
  const categories = [...new Set(observations.map((row) => row.category))];
  const provinces = [...new Set(observations.map((row) => row.province))];
  const filtered = useMemo(() => observations.filter((row) =>
    row.commodity.toLowerCase().includes(query.toLowerCase()) &&
    (!category || row.category === category) && (!province || row.province === province),
  ), [observations, query, category, province]);
  const pageCount = Math.max(1, Math.ceil(filtered.length / pageSize));
  const visible = filtered.slice((page - 1) * pageSize, page * pageSize);
  const commodities = new Set(observations.map((row) => row.slug)).size;
  const regions = new Set(observations.map((row) => row.province)).size;

  useEffect(() => setPage(1), [query, category, province]);
  useEffect(() => setPage((current) => Math.min(current, pageCount)), [pageCount]);

  function reset() {
    setQuery("");
    setCategory("");
    setProvince("");
  }

  return <>
    <div className="overview-strip">
      <div><span>OBSERVASI</span><b>{observations.length}</b></div>
      <div><span>KOMODITAS</span><b>{commodities}</b></div>
      <div><span>PROVINSI</span><b>{regions}</b></div>
      <div><span>PERIODE DATA</span><b>{observations[0] ? monthLabel(observations[0].observedAt) : "—"}</b></div>
    </div>
    <div className="price-filter-panel">
      <label className="search-field"><span>Cari komoditas</span><span className="search-input"><Search size={16}/><input value={query} onChange={(event) => setQuery(event.target.value)} placeholder="Contoh: beras" aria-label="Cari komoditas"/></span></label>
      <label><span>Kategori</span><select value={category} onChange={(event) => setCategory(event.target.value)}><option value="">Semua kategori</option>{categories.map((item) => <option key={item}>{item}</option>)}</select></label>
      <label><span>Provinsi</span><select value={province} onChange={(event) => setProvince(event.target.value)}><option value="">Semua provinsi</option>{provinces.map((item) => <option key={item}>{item}</option>)}</select></label>
      <button className="reset-button" type="button" onClick={reset}><RotateCcw size={14}/>Bersihkan</button>
    </div>
    <div className="result-bar"><b>{filtered.length} harga ditemukan</b><span>Rata-rata bulanan · Badan Pangan Nasional</span></div>
    {visible.length ? <div className="observation-table-wrap"><table className="observation-table"><thead><tr><th>Komoditas</th><th>Harga / satuan</th><th>Provinsi</th><th>Tanggal</th><th>Sumber</th><th/></tr></thead><tbody>{visible.map((row) => <tr key={row.id}>
      <td><div className="food-table-cell"><FoodPhoto name={row.commodity}/><span><Link className="commodity-detail-link" href={`/komoditas/${row.slug}`}>{row.commodity}<ArrowUpRight size={13}/></Link><small>{row.category}</small></span></div></td>
      <td className="table-price">{rupiah(row.price)}<small>/{row.unit}</small></td>
      <td>{row.province}<small>Rata-rata provinsi</small></td>
      <td>{monthLabel(row.observedAt)}</td>
      <td>{row.source}</td>
      <td><Link className="table-arrow" href={`/komoditas/${row.slug}`} aria-label={`Detail ${row.commodity}`}><ArrowUpRight size={16}/></Link></td>
    </tr>)}</tbody></table></div> : <div className="empty-results"><Search size={20}/><b>Harga tidak ditemukan.</b><button type="button" onClick={reset}>Hapus filter</button></div>}
    {filtered.length > pageSize && <nav className="price-pagination" aria-label="Halaman harga">
      <span>{(page - 1) * pageSize + 1}–{Math.min(page * pageSize, filtered.length)} dari {filtered.length}</span>
      <div><button type="button" onClick={() => setPage((current) => Math.max(1, current - 1))} disabled={page === 1} aria-label="Halaman sebelumnya"><ChevronLeft size={17}/></button><span>Halaman {page} / {pageCount}</span><button type="button" onClick={() => setPage((current) => Math.min(pageCount, current + 1))} disabled={page === pageCount} aria-label="Halaman berikutnya"><ChevronRight size={17}/></button></div>
    </nav>}
    <p className="observation-footnote">Harga rata-rata bulanan tingkat konsumen per provinsi; bukan harga transaksi individual.</p>
  </>;
}
