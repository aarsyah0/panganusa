export interface ApiCommodity {
  id: number;
  slug: string;
  name: string;
  description: string | null;
  category: string;
  unit: string;
  is_active: boolean;
}

export interface ApiPrice {
  id: number;
  commodity_id: number;
  commodity_slug: string;
  commodity: string;
  category: string;
  price: string;
  currency: string;
  unit: string;
  grade: string | null;
  region_id: number;
  region: string;
  market_id: number | null;
  market: string | null;
  market_type: string | null;
  market_level: string;
  market_level_code: string;
  price_kind: string;
  observation_kind: string;
  verification_status: string;
  observed_at: string;
  source: string;
}

const apiBase = (process.env.API_BASE_URL ?? process.env.NEXT_PUBLIC_API_BASE_URL ?? "http://127.0.0.1:8080").replace(/\/$/, "");

export async function publicApi<T>(path: string): Promise<T> {
  const response = await fetch(`${apiBase}/api/v1${path}`, { cache: "no-store" });
  if (!response.ok) throw new Error(`PANGANUSA API returned ${response.status}`);
  const body = await response.json() as { success: boolean; data: T };
  if (!body.success || body.data === undefined) throw new Error("Invalid PANGANUSA API response");
  return body.data;
}

export async function getPublicCatalog() {
  try {
    const [commodityPage, prices] = await Promise.all([
      publicApi<{ items: ApiCommodity[] }>("/commodities?limit=100"),
      publicApi<ApiPrice[]>("/prices?limit=100"),
    ]);
    return { commodities: commodityPage.items, prices, error: false };
  } catch {
    return { commodities: [] as ApiCommodity[], prices: [] as ApiPrice[], error: true };
  }
}
