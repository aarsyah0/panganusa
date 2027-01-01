import { DemoModule } from "@/components/modules/demo-module";
const valid=["panen","penjualan","referensi-harga","profil"];
export function generateStaticParams(){
    return valid.map(module=>({module}));
}
export default async function FarmerModulePage({params}:{params:Promise<{module:string}>}){const {module}=await params;return <DemoModule kind="farmer" module={module}/>}
