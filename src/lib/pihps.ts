import type { PriceObservation } from "@/types/price";

const baseUrl = "https://www.bi.go.id/hargapangan/WebSite/TabelHarga";

type Province = { id: number; name: string };
type GridRow = { name?: string; level?: number; [date: string]: unknown };
type RawPoint = { date: string; price: number; province: string; regionId: number };
type SeriesPoint = { date: string; averagePrice: number; minimumPrice: number; maximumPrice: number; provinceCount: number; lowProvince: string; highProvince: string };
export type PihpsCommodity = { slug: string; name: string; category: string; unit: string; averagePrice: number; latestDate: string; changePercent: number | null; minimumPrice: number; maximumPrice: number; lowProvince: string; highProvince: string; provinceCount: number; trend: SeriesPoint[] };
export type PihpsDashboard = { rows: PriceObservation[]; commodities: PihpsCommodity[]; latestDate: string; regionCount: number; error: boolean };

function isDateColumn(value: string) { return /^\d{2}\/\d{2}\/\d{4}$/.test(value); }
function parseDate(value: string) {
  const [day, month, year] = value.split("/").map(Number);
  return `${year}-${String(month).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
}
function parsePrice(value: unknown) {
  if (typeof value === "number") return value;
  if (typeof value !== "string") return NaN;
  return Number(value.replaceAll(",", "").trim());
}
function slugify(value: string) {
  return value.toLowerCase().normalize("NFKD").replace(/[\u0300-\u036f]/g, "").replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
}
function average(values: number[]) { return values.reduce((sum, value) => sum + value, 0) / values.length; }

async function pihpsJson<T>(path: string, params?: URLSearchParams): Promise<T> {
  const url = new URL(`${baseUrl}/${path}`);
  if (params) url.search = params.toString();
  const response = await fetch(url, {
    headers: { "X-Requested-With": "XMLHttpRequest", Accept: "application/json" },
    next: { revalidate: 3600 },
  });
  if (!response.ok) throw new Error(`PIHPS returned ${response.status}`);
  return response.json() as Promise<T>;
}

async function mapLimit<T, R>(items: T[], limit: number, map: (item: T) => Promise<R>) {
  const results: R[] = [];
  for (let index = 0; index < items.length; index += limit) {
    const batch = await Promise.allSettled(items.slice(index, index + limit).map(map));
    for (const result of batch) if (result.status === "fulfilled") results.push(result.value);
  }
  return results;
}

export async function getPihpsDashboard(): Promise<PihpsDashboard> {
  try {
    const provincesResponse = await pihpsJson<{ data: Province[] }>("GetRefProvince");
    const provinces = provincesResponse.data.filter((province) => Number.isFinite(province.id) && province.name);
    if (!provinces.length) return { rows: [], commodities: [], latestDate: "", regionCount: 0, error: true };

    // PIHPS publishes on working days, so use the latest available date in this window.
    const end = new Date();
    const start = new Date(end);
    start.setDate(start.getDate() - 10);
    const dateString = (date: Date) => `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}`;
    const startDate = dateString(start);
    const endDate = dateString(end);

    const regionRows = await mapLimit(provinces, 5, async (province) => {
      const params = new URLSearchParams({
        price_type_id: "1", comcat_id: "", province_id: String(province.id), regency_id: "", market_id: "",
        tipe_laporan: "1", start_date: startDate, end_date: endDate,
      });
      const result = await pihpsJson<{ data?: GridRow[] }>("GetGridDataDaerah", params);
      return { province, items: Array.isArray(result.data) ? result.data : [] };
    });

    const rows: PriceObservation[] = [];
    const rawByCommodity = new Map<string, { name: string; category: string; unit: string; points: RawPoint[] }>();
    for (const { province, items } of regionRows) {
      let category = "Pangan strategis";
      for (const item of items) {
        if (item.level === 1) {
          category = String(item.name ?? category).trim();
          continue;
        }
        if (!item.name || item.level !== 2) continue;
        const name = String(item.name).trim();
        const slug = slugify(name);
        const unit = /minyak goreng/i.test(name) ? "liter" : "kg";
        const points = Object.entries(item)
          .filter(([key, value]) => isDateColumn(key) && value !== null && value !== "" && value !== "-")
          .map(([date, value]) => ({ date: parseDate(date), price: parsePrice(value), province: province.name, regionId: province.id }))
          .filter((point) => Number.isFinite(point.price) && point.price > 0);
        if (!points.length) continue;
        const existing = rawByCommodity.get(slug) ?? { name, category, unit, points: [] };
        existing.points.push(...points);
        rawByCommodity.set(slug, existing);
        const latest = [...points].sort((a, b) => b.date.localeCompare(a.date))[0];
        rows.push({
          id: `pihps-${province.id}-${slug}`, slug, commodity: name, category, grade: "Tidak dicatat",
          price: latest.price, unit, movement: "tidak-tersedia", movementLabel: "",
          regionId: province.id, province: province.name, city: province.name,
          market: "Rata-rata pasar tradisional", marketType: "Pasar tradisional", marketLevel: "Provinsi", marketLevelCode: "province",
          observedAt: latest.date, source: "Bank Indonesia · PIHPS Nasional", verification: "terverifikasi", trend: [],
        });
      }
    }

    const commodities: PihpsCommodity[] = [...rawByCommodity.entries()].map(([slug, commodity]) => {
      const byDate = new Map<string, RawPoint[]>();
      for (const point of commodity.points) byDate.set(point.date, [...(byDate.get(point.date) ?? []), point]);
      const trend = [...byDate.entries()].map(([date, points]) => {
        const low = points.reduce((best, point) => point.price < best.price ? point : best);
        const high = points.reduce((best, point) => point.price > best.price ? point : best);
        return { date, averagePrice: average(points.map((point) => point.price)), minimumPrice: low.price, maximumPrice: high.price, provinceCount: points.length, lowProvince: low.province, highProvince: high.province };
      }).sort((a, b) => a.date.localeCompare(b.date));
      const latest = trend.at(-1)!;
      const previous = trend.at(-2);
      return {
        slug, name: commodity.name, category: commodity.category, unit: commodity.unit,
        averagePrice: latest.averagePrice, latestDate: latest.date,
        changePercent: previous?.averagePrice ? ((latest.averagePrice - previous.averagePrice) / previous.averagePrice) * 100 : null,
        minimumPrice: latest.minimumPrice, maximumPrice: latest.maximumPrice,
        lowProvince: latest.lowProvince, highProvince: latest.highProvince,
        provinceCount: latest.provinceCount, trend: trend.slice(-10),
      };
    }).sort((a, b) => a.name.localeCompare(b.name, "id"));

    rows.sort((a, b) => b.observedAt.localeCompare(a.observedAt) || a.commodity.localeCompare(b.commodity, "id") || a.province.localeCompare(b.province, "id"));
    return { rows, commodities, latestDate: rows[0]?.observedAt ?? "", regionCount: new Set(rows.map((row) => row.regionId)).size, error: rows.length === 0 };
  } catch {
    return { rows: [], commodities: [], latestDate: "", regionCount: 0, error: true };
  }
}

export async function getPihpsPrices(): Promise<{ rows: PriceObservation[]; error: boolean }> {
  const { rows, error } = await getPihpsDashboard();
  return { rows, error };
}
