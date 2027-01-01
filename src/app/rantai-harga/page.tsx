import { SiteHeader } from "@/components/navigation/site-header";
import Link from "next/link";
import { ArrowRight, Boxes, Info, Sprout, Store, Truck, Users } from "lucide-react";

export const instant = false;

type Price = { commodity_slug:string; commodity:string; price:string; unit:string; grade:string|null; region_id:number; region:string; observed_at:string };
type Chain = { level_code:string; level_name:string; unit:string; grade:string|null; average_price:string; sample_count:number; first_observed_at:string; last_observed_at:string };
const stages = [{ code:"farm_gate", title:"Petani", Icon:Sprout },{ code:"collector", title:"Pengumpul", Icon:Boxes },{ code:"distributor", title:"Distributor", Icon:Truck },{ code:"wholesaler", title:"Grosir", Icon:Boxes },{ code:"retail", title:"Pedagang eceran", Icon:Store },{ code:"consumer", title:"Konsumen", Icon:Users }];
const money=(value:string)=>`Rp${new Intl.NumberFormat("id-ID",{maximumFractionDigits:0}).format(Number(value))}`;
async function readChain(){
  const base=(process.env.API_BASE_URL??process.env.NEXT_PUBLIC_API_BASE_URL??"http://127.0.0.1:8080").replace(/\/$/,"");
  try {
    const priceResponse=await fetch(`${base}/api/v1/prices?commodity=beras&limit=100`,{cache:"no-store"});
    if(!priceResponse.ok)return {basis:null as Price|null,rows:[] as Chain[],error:true};
    const prices=(await priceResponse.json() as {data:Price[]}).data;
    const basis=prices[0];if(!basis)return {basis:null,rows:[],error:false};
    const params=new URLSearchParams({commodity:basis.commodity_slug,region_id:String(basis.region_id),unit:basis.unit,days:"30"});if(basis.grade)params.set("grade",basis.grade);
    const response=await fetch(`${base}/api/v1/price-chain?${params}`,{cache:"no-store"});
    if(!response.ok)return {basis,rows:[] as Chain[],error:true};
    return {basis,rows:(await response.json() as {data:Chain[]}).data,error:false};
  } catch{return {basis:null as Price|null,rows:[] as Chain[],error:true}}
}

export default async function PriceChain(){
  const {basis,rows,error}=await readChain();
  return <main className="chain-page"><SiteHeader activeKey="chain"/><section className="section-wrap chain-public"><p className="eyebrow"><span className="eyebrow-line"/>MEMAHAMI PERJALANAN PANGAN</p><h1>Dari lahan ke pasar,<br/><em>harga punya konteks.</em></h1><p className="chain-lead">Bandingkan ringkasan observasi yang dipublikasikan pada tingkat pasar berbeda. Data pada tahap berbeda tidak otomatis berasal dari produk atau transaksi yang sama.</p><div className="module-demo-banner">Selisih harga bukan otomatis laba distributor atau bukti manipulasi. Biaya, mutu, waktu, jumlah sampel, dan cakupan data perlu dipertimbangkan.</div>{error?<div className="chain-note"><Info size={18}/><p>API belum dapat dijangkau. Pastikan backend PANGANUSA dan MariaDB berjalan untuk memuat rantai harga.</p></div>:!basis?<div className="chain-note"><Info size={18}/><p>Belum ada observasi harga beras terpublikasi untuk menyusun perbandingan. Rantai harga tidak diisi dengan angka contoh.</p></div>:<><p className="chain-lead">Komoditas: <b>{basis.commodity}</b> · Wilayah: <b>{basis.region}</b> · Mutu: <b>{basis.grade??"Tidak dicatat"}</b> · Periode: 30 hari terakhir.</p><div className="chain-public-flow">{stages.map(({code,title,Icon},i)=>{const row=rows.find(x=>x.level_code===code);return <article key={code}><span className="chain-public-index">0{i+1}</span><span className="chain-public-icon"><Icon size={20}/></span><b>{title}</b>{row?<><strong>{money(row.average_price)}<small> / {row.unit} · rerata</small></strong><small>{row.sample_count} observasi · {row.first_observed_at.slice(0,10)}—{row.last_observed_at.slice(0,10)}</small></>:<><strong>Belum tersedia</strong><small>Tidak ada observasi sesuai kriteria</small></>}</article>})}</div>{rows.length===0&&<p className="chain-lead">Belum ada observasi yang memenuhi komoditas, wilayah, satuan, mutu, dan rentang waktu terpilih.</p>}</>}<div className="chain-note"><Info size={18}/><p>Selisih antarangka tidak otomatis merupakan keuntungan distributor atau indikasi manipulasi. Transportasi, penyimpanan, penyortiran, tenaga kerja, penyusutan, serta risiko distribusi dapat memengaruhi harga. Jumlah observasi dan rentang waktu dicantumkan agar ringkasan dibaca dengan konteks.</p></div><Link className="button button-primary" href="/harga-pangan">Bandingkan observasi harga <ArrowRight size={15}/></Link></section></main>;
}
