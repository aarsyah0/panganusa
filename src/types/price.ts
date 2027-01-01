export type PriceMovement = "naik" | "turun" | "stabil" | "tidak-tersedia";
export type VerificationStatus = "terverifikasi" | "belum-terverifikasi";
export interface CommodityPrice { slug:string; name:string; price:number; unit:string; movement:PriceMovement; change:string; source:string; observedAt:string; }
export interface PriceObservation { id:string; slug:string; commodity:string; category:string; grade:string; price:number; unit:string; movement:PriceMovement; movementLabel:string; regionId?:number; province:string; city:string; market:string; marketType:string; marketLevel:string; marketLevelCode?:string; observedAt:string; source:string; verification:VerificationStatus; trend:{date:string;price:number}[]; }
