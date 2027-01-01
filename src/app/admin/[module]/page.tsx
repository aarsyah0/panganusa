import {DemoModule} from "@/components/modules/demo-module";
const valid=["harga","komoditas","laporan","sumber-data","pengguna","audit-log"];
export function generateStaticParams(){return valid.map(module=>({module}));}
export default async function AdminModulePage({params}:{params:Promise<{module:string}>}){const {module}=await params;return <DemoModule kind="admin" module={module}/>}
