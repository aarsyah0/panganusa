import { notFound } from "next/navigation";
import { CommodityDetail } from "@/components/commodities/detail";
import { publicApi, type ApiCommodity, type ApiPrice } from "@/lib/public-data";

export const instant = false;

export default async function CommodityPage({ params }: { params: Promise<{ slug: string }> }) {
  const { slug } = await params;
  let commodity: ApiCommodity;
  let observations: ApiPrice[] = [];
  let error = false;
  try {
    commodity = await publicApi<ApiCommodity>(`/commodities/${encodeURIComponent(slug)}`);
    const prices = await publicApi<ApiPrice[]>(`/prices?commodity=${encodeURIComponent(slug)}&limit=100`);
    observations = prices.filter((row) => row.commodity_slug === slug);
  } catch {
    try {
      const catalog = await publicApi<{ items: ApiCommodity[] }>("/commodities?limit=100");
      const found = catalog.items.find((item) => item.slug === slug);
      if (!found) notFound();
      commodity = found;
      error = true;
    } catch {
      notFound();
    }
  }
  return <CommodityDetail commodity={commodity} observations={observations} error={error} />;
}
