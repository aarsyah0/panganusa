export interface Commodity {id:string;slug:string;name:string;category:string;unit:string;grade:string;description:string}
export interface Farmer {id:string;name:string;province:string;city:string;commodities:string[];scale:string}
export interface Harvest {id:string;commodityId:string;date:string;quantity:number;unit:string;grade:string;location:string;notes:string}
export interface SaleRecord {id:string;commodityId:string;date:string;quantity:number;unit:string;unitPrice:number;buyerType:string;location:string}
export type ReportStatus="Menunggu Verifikasi"|"Sedang Ditinjau"|"Terverifikasi"|"Ditolak";
export interface CommunityReport {id:string;commodityId:string;price:number;unit:string;province:string;city:string;market:string;level:string;observedAt:string;submittedAt:string;status:ReportStatus;notes:string}
export interface AuditLog {id:string;activity:string;actor:string;module:string;timestamp:string;description:string}
