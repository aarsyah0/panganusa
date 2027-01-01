import type {Farmer,Harvest,SaleRecord} from "@/types/platform";
export const demoFarmer:Farmer={id:"farmer-demo",name:"Siti Rahmawati",province:"Jawa Barat",city:"Kabupaten Garut",commodities:["beras","cabai-merah"],scale:"Usaha tani keluarga"};
export const harvests:Harvest[]=[{id:"PN-001",commodityId:"beras",date:"2026-12-12",quantity:850,unit:"kg",grade:"Medium",location:"Garut, Jawa Barat",notes:"Panen musim hujan"},{id:"PN-002",commodityId:"cabai-merah",date:"2026-12-18",quantity:75,unit:"kg",grade:"Segar",location:"Garut, Jawa Barat",notes:"Panen petik pertama"}];
export const sales:SaleRecord[]=[{id:"JL-001",commodityId:"beras",date:"2026-12-15",quantity:300,unit:"kg",unitPrice:12800,buyerType:"Pengumpul",location:"Garut, Jawa Barat"}];
