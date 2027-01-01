"use client";

import { useCallback, useEffect, useState, type FormEvent } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { ArrowUpRight, Plus, RefreshCw } from "lucide-react";
import { ApiError, apiRequest } from "@/lib/api";
import { authApi, type SessionUser } from "@/lib/api";
import { ReportReview } from "@/components/modules/report-review";
import type { ApiCommodity, ApiPrice } from "@/lib/public-data";

type Region = { id: number; name: string; level: string };
type Ref = { id: number; code: string; name: string; symbol?: string };
type Profile = { id: number; region_id: number; region: string; farm_name: string | null; display_name: string | null; land_area_hectares: string | null; profile_description: string | null; verification_state: string };
type Harvest = { id: number; commodity_id: number; commodity: string; region_id: number; region: string; harvest_date: string; estimated_quantity: string | null; actual_quantity: string | null; unit: string; grade: string | null; status: string; notes: string | null };
type Sale = { id: number; commodity: string; region: string; quantity: string; unit: string; unit_price: string; total_amount: string; buyer_type: string | null; transaction_at: string; verification_state: string; status: string };

const farmerLinks = [["Ringkasan", "/petani"], ["Data Panen", "/petani/panen"], ["Penjualan", "/petani/penjualan"], ["Referensi Harga", "/petani/referensi-harga"], ["Profil Saya", "/petani/profil"]];
const adminLinks = [["Ringkasan", "/admin"], ["Data Harga", "/admin/harga"], ["Komoditas", "/admin/komoditas"], ["Laporan Masyarakat", "/admin/laporan"]];
const money = (value: string) => `Rp${new Intl.NumberFormat("id-ID").format(Number(value))}`;
const errorText = (error: unknown) => error instanceof ApiError ? error.message : "Permintaan API gagal. Coba muat ulang halaman.";

function WorkspaceNav({ kind, module, user, onLogout }: { kind: "farmer" | "admin"; module: string; user: SessionUser; onLogout: () => void }) {
  const links = kind === "farmer" ? farmerLinks : adminLinks;
  const base = kind === "farmer" ? "/petani" : "/admin";
  const currentPath = base + (module ? `/${module}` : "");
  return <aside className="dashboard-sidebar"><Link className="wordmark" href="/"><span className="brand-mark">PN</span><span>PANGAN<span>USA</span><small>{kind === "farmer" ? "RUANG PETANI" : "ADMINISTRASI"}</small></span></Link><nav aria-label="Navigasi dashboard">{links.map(([label, url]) => <Link className={url === currentPath ? "selected" : ""} key={url} href={url}>{label}</Link>)}</nav><div className="dashboard-account"><b>{user.display_name}</b><span>{user.email}</span><small>{user.role === "farmer" ? "Petani" : user.role === "verifier" ? "Verifikator" : "Administrator"}</small><button type="button" onClick={onLogout}>Keluar</button></div></aside>;
}

function DemoModuleContent({ kind, module = "", user, onLogout }: { kind: "farmer" | "admin"; module?: string; user: SessionUser; onLogout: () => void }) {
  const links = kind === "farmer" ? farmerLinks : adminLinks;
  const base = kind === "farmer" ? "/petani" : "/admin";
  const currentPath = base + (module ? `/${module}` : "");
  const title = links.find((entry) => entry[1] === currentPath)?.[0] ?? (module === "laporan" ? "Laporan Masyarakat" : "Ringkasan");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [busy, setBusy] = useState(false);
  const [profile, setProfile] = useState<Profile | null>(null);
  const [harvests, setHarvests] = useState<Harvest[]>([]);
  const [sales, setSales] = useState<Sale[]>([]);
  const [prices, setPrices] = useState<ApiPrice[]>([]);
  const [commodities, setCommodities] = useState<ApiCommodity[]>([]);
  const [regions, setRegions] = useState<Region[]>([]);
  const [units, setUnits] = useState<Ref[]>([]);

  const load = useCallback(async () => {
    setError("");
    try {
      if (kind === "farmer") {
        if (module === "panen") setHarvests(await apiRequest<Harvest[]>("/farmer/harvests?limit=100"));
        else if (module === "penjualan") setSales(await apiRequest<Sale[]>("/farmer/sales?limit=100"));
        else if (module === "referensi-harga") setPrices(await apiRequest<ApiPrice[]>("/prices?limit=100"));
        else {
          const result = await apiRequest<Profile | null>("/farmer/profile");
          setProfile(result);
          if (!module) {
            const [harvestRows, salesRows] = await Promise.all([apiRequest<Harvest[]>("/farmer/harvests?limit=5"), apiRequest<Sale[]>("/farmer/sales?limit=5")]);
            setHarvests(harvestRows); setSales(salesRows);
          }
        }
        if (module === "panen" || module === "penjualan" || module === "profil") {
          const [commodityPage, regionRows, unitRows] = await Promise.all([apiRequest<{ items: ApiCommodity[] }>("/commodities?limit=100"), apiRequest<Region[]>("/regions?level=province"), apiRequest<Ref[]>("/units")]);
          setCommodities(commodityPage.items); setRegions(regionRows); setUnits(unitRows);
        }
      } else if (module === "harga" || !module) {
        const [commodityPage, priceRows] = await Promise.all([apiRequest<{ items: ApiCommodity[] }>("/commodities?limit=100"), apiRequest<ApiPrice[]>("/prices?limit=100")]);
        setCommodities(commodityPage.items); setPrices(priceRows);
      } else if (module === "komoditas") {
        const result = await apiRequest<{ items: ApiCommodity[] }>("/commodities?limit=100"); setCommodities(result.items);
      }
    } catch (cause) { setError(errorText(cause)); }
  }, [kind, module]);

  useEffect(() => {
    const timer = window.setTimeout(() => { void load(); }, 0);
    return () => window.clearTimeout(timer);
  }, [load]);

  async function submit(event: FormEvent<HTMLFormElement>, path: string, build: (data: FormData) => object, success: string) {
    event.preventDefault(); const form = event.currentTarget; setBusy(true); setError(""); setNotice("");
    try { await apiRequest(path, { method: "POST", body: JSON.stringify(build(new FormData(form))) }); setNotice(success); form.reset(); await load(); }
    catch (cause) { setError(errorText(cause)); }
    finally { setBusy(false); }
  }

  const unavailable = kind === "admin" && ["sumber-data", "pengguna", "audit-log"].includes(module);
  const forbidden = error.toLowerCase().includes("autentikasi") || error.toLowerCase().includes("izin") || error.toLowerCase().includes("akses");
  return <div className="dashboard-layout"><WorkspaceNav kind={kind} module={module} user={user} onLogout={onLogout}/><main className="dashboard-main"><header className="dashboard-top"><Link href="/">← Situs publik</Link><span>{kind === "farmer" ? "Ruang Petani" : "Panel Admin"}</span></header><div className="dashboard-content dashboard-panel-content"><div className="dashboard-kicker">{kind === "farmer" ? "USAHA TANI" : "ADMINISTRASI"}</div><h1>{title}</h1>{error && <div className="auth-message error" role="alert">{error}{forbidden && <> <Link href="/login">Masuk atau gunakan akun dengan peran yang sesuai.</Link></>}</div>}{notice && <p className="module-notice" role="status">{notice}</p>}
    <div className="module-heading"><div><h2>{title}</h2><p>Data diambil langsung dari API PANGANUSA.</p></div><button className="reset-button" type="button" onClick={() => void load()}><RefreshCw size={14}/>Muat ulang</button></div>
    {module === "laporan" && kind === "admin" ? <ReportReview/> : unavailable ? <div className="module-empty"><h2>Endpoint backend belum tersedia</h2><p>Modul {title.toLowerCase()} belum memiliki endpoint baca/tulis. Halaman ini tidak menampilkan data contoh dan belum dapat mengubah data.</p></div> : kind === "farmer" && (module === "panen" || !module) ? <>
      {module === "panen" && <form className="report-form" onSubmit={(event) => submit(event, "/farmer/harvests", (data) => ({ commodity_id: Number(data.get("commodity_id")), region_id: Number(data.get("region_id")), harvest_date: String(data.get("harvest_date")), estimated_quantity: String(data.get("quantity") || "") || null, actual_quantity: null, unit: String(data.get("unit")), grade: String(data.get("grade") || "") || null, notes: String(data.get("notes") || "") || null }), "Catatan panen tersimpan.")}><div className="report-fields"><label>Komoditas<select name="commodity_id" required>{commodities.map((item) => <option key={item.id} value={item.id}>{item.name}</option>)}</select></label><label>Wilayah<select name="region_id" required>{regions.map((item) => <option key={item.id} value={item.id}>{item.name}</option>)}</select></label><label>Tanggal panen<input name="harvest_date" type="date" required/></label><label>Perkiraan jumlah<input name="quantity" type="number" step="0.001" min="0" required/></label><label>Satuan<select name="unit" required>{units.map((item) => <option key={item.id} value={item.code}>{item.name} ({item.symbol})</option>)}</select></label><label>Mutu<input name="grade" maxLength={100}/></label><label className="report-description">Catatan<textarea name="notes" rows={3}/></label></div><button className="button button-primary" disabled={busy || !regions.length}>{busy ? "Menyimpan…" : <><Plus size={15}/>Catat panen</>}</button>{!regions.length && <p className="module-notice">Data wilayah belum tersedia di database, jadi pencatatan panen belum dapat dikirim.</p>}</form>}
      <div className="module-table-wrap"><table className="module-table"><thead><tr><th>Komoditas</th><th>Tanggal panen</th><th>Jumlah</th><th>Wilayah</th><th>Status</th></tr></thead><tbody>{harvests.map((row) => <tr key={row.id}><td>{row.commodity}<small>{row.grade ?? "Mutu tidak dicatat"}</small></td><td>{row.harvest_date}</td><td>{row.actual_quantity ?? row.estimated_quantity ?? "—"} {row.unit}</td><td>{row.region}</td><td>{row.status}</td></tr>)}</tbody></table></div>{!harvests.length && <p className="module-empty">Belum ada catatan panen pada akun ini.</p>}</>
    : kind === "farmer" && module === "penjualan" ? <><form className="report-form" onSubmit={(event) => submit(event, "/farmer/sales", (data) => ({ commodity_id: Number(data.get("commodity_id")), region_id: Number(data.get("region_id")), quantity: String(data.get("quantity")), unit: String(data.get("unit")), unit_price: String(data.get("unit_price")), buyer_type: String(data.get("buyer_type") || "") || null, transaction_at: `${String(data.get("transaction_at"))}:00`, grade: String(data.get("grade") || "") || null }), "Catatan penjualan tersimpan.")}><div className="report-fields"><label>Komoditas<select name="commodity_id" required>{commodities.map((item) => <option key={item.id} value={item.id}>{item.name}</option>)}</select></label><label>Wilayah<select name="region_id" required>{regions.map((item) => <option key={item.id} value={item.id}>{item.name}</option>)}</select></label><label>Jumlah<input name="quantity" type="number" min="0.001" step="0.001" required/></label><label>Satuan<select name="unit" required>{units.map((item) => <option key={item.id} value={item.code}>{item.name} ({item.symbol})</option>)}</select></label><label>Harga per satuan (Rp)<input name="unit_price" type="number" min="0" step="0.01" required/></label><label>Waktu transaksi<input name="transaction_at" type="datetime-local" required/></label><label>Jenis pembeli<input name="buyer_type" maxLength={48}/></label><label>Mutu<input name="grade" maxLength={100}/></label></div><button className="button button-primary" disabled={busy || !regions.length}>{busy ? "Menyimpan…" : "Catat penjualan"}</button>{!regions.length && <p className="module-notice">Data wilayah belum tersedia di database.</p>}</form><div className="module-table-wrap"><table className="module-table"><thead><tr><th>Komoditas</th><th>Waktu</th><th>Jumlah</th><th>Harga/unit</th><th>Pembeli</th><th>Verifikasi</th></tr></thead><tbody>{sales.map((row) => <tr key={row.id}><td>{row.commodity}</td><td>{row.transaction_at}</td><td>{row.quantity} {row.unit}</td><td>{money(row.unit_price)}</td><td>{row.buyer_type ?? "Tidak dicatat"}</td><td>{row.verification_state}</td></tr>)}</tbody></table></div>{!sales.length && <p className="module-empty">Belum ada catatan penjualan pada akun ini.</p>}</>
    : kind === "farmer" && module === "referensi-harga" ? <div className="module-cards">{prices.map((row) => <article key={row.id}><span>{row.commodity} · {row.grade ?? "Mutu tidak dicatat"}</span><b>{money(row.price)} / {row.unit}</b><small>{row.market ?? "Pasar tidak dicatat"} · {row.region}</small><small>{row.observed_at} · {row.source} · {row.verification_status}</small></article>)}</div>
    : kind === "farmer" && module === "profil" ? <><form className="report-form" onSubmit={(event) => submit(event, "/farmer/profile", (data) => ({ region_id: Number(data.get("region_id")), farm_name: String(data.get("farm_name") || "") || null, display_name: String(data.get("display_name") || "") || null, land_area_hectares: String(data.get("land_area_hectares") || "") || null, profile_description: String(data.get("profile_description") || "") || null }), "Profil petani tersimpan.")}><div className="report-fields"><label>Nama usaha tani<input name="farm_name" defaultValue={profile?.farm_name ?? ""}/></label><label>Nama publik<input name="display_name" defaultValue={profile?.display_name ?? ""}/></label><label>Wilayah<select name="region_id" defaultValue={profile?.region_id ?? ""} required>{regions.map((item) => <option key={item.id} value={item.id}>{item.name}</option>)}</select></label><label>Luas lahan (hektare)<input name="land_area_hectares" type="number" min="0" step="0.001" defaultValue={profile?.land_area_hectares ?? ""}/></label><label className="report-description">Deskripsi<textarea name="profile_description" rows={4} defaultValue={profile?.profile_description ?? ""}/></label></div><button className="button button-primary" disabled={busy || !regions.length}>{busy ? "Menyimpan…" : "Simpan profil"}</button>{!regions.length && <p className="module-notice">Data wilayah belum tersedia di database; profil belum dapat dibuat.</p>}</form><p className="module-notice">Status verifikasi profil: {profile?.verification_state ?? "Belum memiliki profil"}</p></>
    : kind === "admin" && module === "komoditas" ? <div className="module-cards">{commodities.map((item) => <article key={item.id}><span>{item.category} · {item.unit}</span><b>{item.name}</b><small>{item.description ?? "Tanpa deskripsi"}</small><button className="inline-action" onClick={async () => { const name = window.prompt("Nama komoditas", item.name); if (!name?.trim()) return; try { await apiRequest(`/commodities/${item.id}`, { method: "PATCH", body: JSON.stringify({ name: name.trim(), description: item.description, is_active: item.is_active }) }); setNotice("Komoditas diperbarui."); await load(); } catch (cause) { setError(errorText(cause)); } }}><ArrowUpRight size={14}/>Ubah nama</button>{item.is_active && <button className="inline-action" onClick={async () => { if (!window.confirm(`Nonaktifkan ${item.name}?`)) return; try { await apiRequest(`/commodities/${item.id}`, { method: "DELETE" }); setNotice("Komoditas dinonaktifkan."); await load(); } catch (cause) { setError(errorText(cause)); } }}>Nonaktifkan</button>}</article>)}</div>
    : kind === "admin" && (module === "harga" || !module) ? <><div className="module-stats"><article><span>KOMODITAS AKTIF</span><b>{commodities.length}</b><small>Dari API</small></article><article><span>OBSERVASI TERBIT</span><b>{prices.length}</b><small>Dari API</small></article></div><div className="module-table-wrap"><table className="module-table"><thead><tr><th>Komoditas</th><th>Harga</th><th>Lokasi / pasar</th><th>Pengamatan</th><th>Status</th></tr></thead><tbody>{prices.map((row) => <tr key={row.id}><td>{row.commodity}<small>{row.grade ?? "Mutu tidak dicatat"}</small></td><td>{money(row.price)} / {row.unit}</td><td>{row.market ?? "Tidak dicatat"}<small>{row.region} · {row.market_level}</small></td><td>{row.observed_at}</td><td>{row.verification_status}</td></tr>)}</tbody></table></div>{!prices.length && <p className="module-empty">Belum ada observasi harga terpublikasi. Endpoint admin untuk menambah atau mengubah observasi belum tersedia.</p>}</>
    : kind === "farmer" ? <div className="module-empty"><h2>Data profil petani</h2><p>{profile ? `${profile.display_name ?? "Petani"} · ${profile.region} · ${profile.verification_state}` : "Profil belum dibuat untuk akun ini."}</p><p>Catatan panen dan penjualan tersimpan melalui endpoint petani setelah akun memiliki izin yang sesuai.</p></div>
    : <div className="module-empty"><h2>Modul backend belum tersedia</h2><p>Fitur ini menunggu endpoint backend sebelum dapat menampilkan atau menyimpan data.</p></div>}
  </div></main></div>;
}

export function DemoModule({ kind, module = "" }: { kind: "farmer" | "admin"; module?: string }) {
  const [user, setUser] = useState<SessionUser | null>(null);
  const [status, setStatus] = useState<"loading" | "ready" | "unauthenticated" | "forbidden" | "unavailable">("loading");
  const router = useRouter();
  useEffect(() => {
    authApi.me().then((session) => {
      const allowed = kind === "farmer" ? session.role === "farmer" : ["administrator", "super_administrator", "verifier"].includes(session.role);
      setUser(session);
      setStatus(allowed ? "ready" : "forbidden");
    }).catch((error: unknown) => {
      if (error instanceof ApiError && error.status === 401) setStatus("unauthenticated");
      else setStatus("unavailable");
    });
  }, [kind]);
  async function logout() { try { await authApi.logout(); } finally { router.replace("/login"); router.refresh(); } }
  if (status === "loading") return <main className="access-state"><p>Memeriksa sesi dan izin akun…</p></main>;
  if (status !== "ready" || !user) {
    const unauthenticated = status === "unauthenticated";
    const unavailable = status === "unavailable";
    return <main className="access-state"><div><p className="eyebrow"><span className="eyebrow-line"/>AKSES DASHBOARD</p><h1>{unavailable ? "Sesi belum dapat diperiksa." : unauthenticated ? "Sesi tidak terbaca atau sudah berakhir." : "Role akun ini belum memiliki akses."}</h1><p>{unavailable ? "Layanan akun belum dapat dijangkau. Coba muat ulang halaman setelah backend tersedia." : unauthenticated ? "Masuk kembali. Jika tetap terjadi, buka situs dan API dengan host yang sama agar cookie sesi terbaca." : `Dashboard ini memerlukan role ${kind === "farmer" ? "Petani" : "Administrator atau Verifikator"}.`}</p><div>{!unavailable && <Link className="button button-primary" href="/login">{unauthenticated ? "Masuk kembali" : "Masuk dengan akun lain"}</Link>}<Link className="underlined-link" href="/">Kembali ke beranda</Link></div></div></main>;
  }
  return <DemoModuleContent kind={kind} module={module} user={user} onLogout={logout}/>;
}
