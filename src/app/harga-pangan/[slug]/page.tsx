import { notFound } from "next/navigation";
import { CommodityDetail } from "@/components/commodities/detail";
import { getBapanasDashboard } from "@/lib/bapanas";

export const instant = false;

export default async function PriceCommodityPage({ params }: { params: Promise<{ slug: string }> }) {
  const { slug } = await params;
  const data = await getBapanasDashboard();
  const commodity = data.commodities.find((item) => item.slug === slug);
  if (!commodity) notFound();
  const observations = data.rows.filter((row) => row.slug === slug);
  return <CommodityDetail commodity={commodity} observations={observations} error={data.error} />;
}
