import type { CommodityPrice } from "@/types/price";

export const featuredPrices: CommodityPrice[] = [
  { slug: "beras", name: "Beras medium", price: 14200, unit: "kg", movement: "stabil", change: "± 0%", source: "Pasar Induk Beras Cipinang", observedAt: "23 Des 2026" },
  { slug: "cabai-merah", name: "Cabai merah keriting", price: 38600, unit: "kg", movement: "naik", change: "+ 2,4%", source: "Pantauan pasar", observedAt: "23 Des 2026" },
  { slug: "bawang-merah", name: "Bawang merah", price: 32100, unit: "kg", movement: "turun", change: "− 1,1%", source: "Pantauan pasar", observedAt: "22 Des 2026" },
  { slug: "telur-ayam", name: "Telur ayam ras", price: 28700, unit: "kg", movement: "naik", change: "+ 0,8%", source: "Pantauan pasar", observedAt: "23 Des 2026" },
  { slug: "minyak-goreng", name: "Minyak goreng curah", price: 17400, unit: "liter", movement: "stabil", change: "± 0%", source: "Pantauan pasar", observedAt: "22 Des 2026" },
];

export const popularCommodities = [
  { name: "Beras", category: "Pangan pokok", slug: "beras", icon: "01" },
  { name: "Cabai", category: "Sayuran", slug: "cabai-merah", icon: "02" },
  { name: "Bawang merah", category: "Sayuran", slug: "bawang-merah", icon: "03" },
  { name: "Telur ayam", category: "Protein", slug: "telur-ayam", icon: "04" },
];

import type { PriceObservation } from "@/types/price";
const trend = (base:number,deltas:number[]) => deltas.map((delta,index)=>({date:`${index+1} Des`,price:base+delta}));
export const priceObservations:PriceObservation[] = [
{id:"obs-beras-jkt",slug:"beras",commodity:"Beras medium",category:"Pangan pokok",grade:"Medium",price:14200,unit:"kg",movement:"stabil",movementLabel:"± 0%",province:"DKI Jakarta",city:"Jakarta Timur",market:"Pasar Induk Beras Cipinang",marketType:"Pasar induk",marketLevel:"Eceran",observedAt:"23 Des 2026",source:"Pantauan pasar ilustratif",verification:"belum-terverifikasi",trend:trend(14200,[-200,-100,0,100,0,0,0])},
{id:"obs-beras-jbr",slug:"beras",commodity:"Beras medium",category:"Pangan pokok",grade:"Medium",price:13600,unit:"kg",movement:"turun",movementLabel:"− 0,7%",province:"Jawa Barat",city:"Bandung",market:"Pasar Kosambi",marketType:"Pasar tradisional",marketLevel:"Eceran",observedAt:"22 Des 2026",source:"Contoh observasi komunitas",verification:"belum-terverifikasi",trend:trend(13600,[100,200,100,0,100,0,-100])},
{id:"obs-chili-jkt",slug:"cabai-merah",commodity:"Cabai merah keriting",category:"Sayuran",grade:"Segar",price:38600,unit:"kg",movement:"naik",movementLabel:"+ 2,4%",province:"DKI Jakarta",city:"Jakarta Selatan",market:"Pasar Minggu",marketType:"Pasar tradisional",marketLevel:"Eceran",observedAt:"23 Des 2026",source:"Pantauan pasar ilustratif",verification:"belum-terverifikasi",trend:trend(38600,[-1800,-900,-1200,-500,300,900,0])},
{id:"obs-chili-jtg",slug:"cabai-merah",commodity:"Cabai merah keriting",category:"Sayuran",grade:"Segar",price:35400,unit:"kg",movement:"naik",movementLabel:"+ 1,8%",province:"Jawa Tengah",city:"Semarang",market:"Pasar Johar",marketType:"Pasar tradisional",marketLevel:"Eceran",observedAt:"21 Des 2026",source:"Contoh observasi komunitas",verification:"belum-terverifikasi",trend:trend(35400,[-1000,-700,-500,-300,100,400,0])},
{id:"obs-onion-jbr",slug:"bawang-merah",commodity:"Bawang merah",category:"Sayuran",grade:"Sedang",price:32100,unit:"kg",movement:"turun",movementLabel:"− 1,1%",province:"Jawa Barat",city:"Bandung",market:"Pasar Kosambi",marketType:"Pasar tradisional",marketLevel:"Eceran",observedAt:"22 Des 2026",source:"Pantauan pasar ilustratif",verification:"belum-terverifikasi",trend:trend(32100,[1200,900,800,400,300,100,0])},
{id:"obs-eggs-jkt",slug:"telur-ayam",commodity:"Telur ayam ras",category:"Protein",grade:"Ras",price:28700,unit:"kg",movement:"naik",movementLabel:"+ 0,8%",province:"DKI Jakarta",city:"Jakarta Pusat",market:"Pasar Senen",marketType:"Pasar tradisional",marketLevel:"Eceran",observedAt:"23 Des 2026",source:"Pantauan pasar ilustratif",verification:"belum-terverifikasi",trend:trend(28700,[-300,-200,-100,0,100,0,0])},
{id:"obs-oil-jtg",slug:"minyak-goreng",commodity:"Minyak goreng curah",category:"Bahan pokok",grade:"Curah",price:17400,unit:"liter",movement:"stabil",movementLabel:"± 0%",province:"Jawa Tengah",city:"Semarang",market:"Pasar Johar",marketType:"Pasar tradisional",marketLevel:"Eceran",observedAt:"22 Des 2026",source:"Contoh observasi komunitas",verification:"belum-terverifikasi",trend:trend(17400,[-100,0,100,0,0,0,0])},
];
