import type { PriceObservation } from "@/types/price";

const catalogUrl = "https://data.badanpangan.go.id/api/v1/dataset/data.json";
const datasetTitle = "Rata-rata Harga Pangan Bulanan Tingkat Konsumen Provinsi";
const monthNumbers: Record<string, string> = {
  Januari: "01", Februari: "02", Maret: "03", April: "04", Mei: "05", Juni: "06",
  Juli: "07", Agustus: "08", September: "09", Oktober: "10", November: "11", Desember: "12",
};

type CatalogDistribution = { format?: string; downloadURL?: string };
type CatalogDataset = {
  title?: string;
  accesslevel?: string;
  issued?: string;
  distribution?: CatalogDistribution[];
};
type Catalog = { dataset?: CatalogDataset[] };
type JsonRow = Record<string, unknown>;
type OpenRows = { records: JsonRow[]; title: string };
type RawPoint = { date: string; price: number; province: string; regionId: number };
type SeriesPoint = { date: string; averagePrice: number; minimumPrice: number; maximumPrice: number; provinceCount: number; lowProvince: string; highProvince: string };
export type BapanasCommodity = { slug: string; name: string; category: string; unit: string; averagePrice: number; latestDate: string; changePercent: number | null; minimumPrice: number; maximumPrice: number; lowProvince: string; highProvince: string; provinceCount: number; trend: SeriesPoint[] };
export type BapanasDashboard = { rows: PriceObservation[]; commodities: BapanasCommodity[]; latestDate: string; regionCount: number; error: boolean };

let openRowsCache: { expiresAt: number; value: OpenRows } | null = null;
let openRowsRequest: Promise<OpenRows> | null = null;

function slugify(value: string) {
  return value.toLowerCase().normalize("NFKD").replace(/[\u0300-\u036f]/g, "").replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
}

function categoryFor(name: string) {
  if (/beras|jagung|gandum|singkong|ubi/i.test(name)) return "Serealia & umbi";
  if (/kedelai|kacang/i.test(name)) return "Kacang-kacangan";
  if (/cabai|bawang|tomat|sayur/i.test(name)) return "Hortikultura";
  if (/minyak/i.test(name)) return "Minyak & lemak";
  if (/daging|ayam|sapi|telur|ikan/i.test(name)) return "Protein hewani";
  if (/gula/i.test(name)) return "Pemanis";
  return "Pangan strategis";
}

function asRow(value: unknown): JsonRow | null {
  if (Array.isArray(value)) return Object.fromEntries(value.map((item, index) => [String(index), item]));
  if (value && typeof value === "object") return value as JsonRow;
  return null;
}

function recordsFrom(value: unknown): JsonRow[] {
  if (Array.isArray(value)) return value.map(asRow).filter((row): row is JsonRow => row !== null);
  if (!value || typeof value !== "object") return [];
  const rows = Object.values(value as Record<string, unknown>).map(asRow).filter((row): row is JsonRow => row !== null);
  return rows.filter((row) => row["0"] !== "Kode Provinsi");
}

function parsePrice(value: unknown) {
  if (typeof value === "number") return value;
  if (typeof value !== "string") return NaN;
  const normalized = value.replace(/[^\d,.-]/g, "").replaceAll(",", "");
  return Number(normalized);
}

async function getOpenDatasetUrl() {
  const response = await fetch(catalogUrl, { next: { revalidate: 3600 } });
  if (!response.ok) throw new Error(`Bapanas catalog returned ${response.status}`);
  const catalog = await response.json() as Catalog;
  const datasets = (catalog.dataset ?? [])
    .filter((item) => item.accesslevel?.toLowerCase() === "terbuka" && item.title?.startsWith(datasetTitle))
    .sort((a, b) => (b.issued ?? "").localeCompare(a.issued ?? ""));
  for (const dataset of datasets) {
    const resource = dataset.distribution?.find((item) => item.format?.toLowerCase() === "json" && item.downloadURL);
    if (resource?.downloadURL) return { url: `${resource.downloadURL}/json`, title: dataset.title ?? datasetTitle };
  }
  throw new Error("Open Bapanas consumer price dataset is not listed");
}

async function getOpenRows() {
  if (openRowsCache && openRowsCache.expiresAt > Date.now()) return openRowsCache.value;
  if (openRowsRequest) return openRowsRequest;

  const request = (async () => {
    const dataset = await getOpenDatasetUrl();
    // This file is larger than Next.js's per-item data-cache limit, so cache the parsed rows in process memory.
    const response = await fetch(dataset.url, { cache: "no-store" });
    if (!response.ok) throw new Error(`Bapanas price dataset returned ${response.status}`);
    return { records: recordsFrom(await response.json()), title: dataset.title };
  })();
  openRowsRequest = request;
  try {
    const value = await request;
    openRowsCache = { value, expiresAt: Date.now() + 86400 * 1000 };
    return value;
  } finally {
    if (openRowsRequest === request) openRowsRequest = null;
  }
}

function monthDate(year: string, month: string) {
  const monthNumber = monthNumbers[month];
  if (!/^\d{4}$/.test(year) || !monthNumber) return null;
  return `${year}-${monthNumber}-01`;
}

function average(values: number[]) { return values.reduce((sum, value) => sum + value, 0) / values.length; }

export async function getBapanasDashboard(): Promise<BapanasDashboard> {
  try {
    const { records } = await getOpenRows();
    const byCommodity = new Map<string, { name: string; points: RawPoint[] }>();
    for (const row of records) {
      const province = String(row["1"] ?? "").trim();
      const provinceId = Number(row["0"]);
      const name = String(row["2"] ?? "").trim();
      const date = monthDate(String(row["3"] ?? ""), String(row["4"] ?? ""));
      const price = parsePrice(row["5"]);
      if (!province || !Number.isFinite(provinceId) || !name || !date || !Number.isFinite(price) || price <= 0) continue;
      const slug = slugify(name);
      const commodity = byCommodity.get(slug) ?? { name, points: [] };
      commodity.points.push({ date, price, province, regionId: provinceId });
      byCommodity.set(slug, commodity);
    }

    const commodities: BapanasCommodity[] = [...byCommodity.entries()].map(([slug, commodity]) => {
      const byDate = new Map<string, RawPoint[]>();
      for (const point of commodity.points) byDate.set(point.date, [...(byDate.get(point.date) ?? []), point]);
      const trend = [...byDate.entries()].map(([date, points]) => {
        const low = points.reduce((best, point) => point.price < best.price ? point : best);
        const high = points.reduce((best, point) => point.price > best.price ? point : best);
        return { date, averagePrice: average(points.map((point) => point.price)), minimumPrice: low.price, maximumPrice: high.price, provinceCount: new Set(points.map((point) => point.regionId)).size, lowProvince: low.province, highProvince: high.province };
      }).sort((a, b) => a.date.localeCompare(b.date));
      const latest = trend.at(-1)!;
      const previous = trend.at(-2);
      return {
        slug, name: commodity.name, category: categoryFor(commodity.name), unit: /minyak/i.test(commodity.name) ? "liter" : "kg",
        averagePrice: latest.averagePrice, latestDate: latest.date,
        changePercent: previous?.averagePrice ? ((latest.averagePrice - previous.averagePrice) / previous.averagePrice) * 100 : null,
        minimumPrice: latest.minimumPrice, maximumPrice: latest.maximumPrice,
        lowProvince: latest.lowProvince, highProvince: latest.highProvince,
        provinceCount: latest.provinceCount, trend: trend.slice(-10),
      };
    }).sort((a, b) => a.name.localeCompare(b.name, "id"));

    const latestDate = commodities.reduce((latest, item) => item.latestDate > latest ? item.latestDate : latest, "");
    const cutoff = new Date(`${latestDate.slice(0, 7)}-01T00:00:00Z`);
    cutoff.setUTCMonth(cutoff.getUTCMonth() - 11);
    const cutoffDate = cutoff.toISOString().slice(0, 7);
    const rows: PriceObservation[] = [...byCommodity.entries()].flatMap(([slug, commodity]) => commodity.points
      .filter((point) => point.date.slice(0, 7) >= cutoffDate)
      .map((point): PriceObservation => ({
        id: `bapanas-${point.regionId}-${slug}-${point.date}`, slug, commodity: commodity.name, category: categoryFor(commodity.name), grade: "Tidak dicatat",
        price: point.price, unit: /minyak/i.test(commodity.name) ? "liter" : "kg", movement: "tidak-tersedia", movementLabel: "",
        regionId: point.regionId, province: point.province, city: point.province, market: "Rata-rata konsumen tingkat provinsi", marketType: "Eceran", marketLevel: "Provinsi", marketLevelCode: "province",
        observedAt: point.date, source: "Badan Pangan Nasional · Open Data Pangan", verification: "terverifikasi", trend: [],
      })))
      .sort((a, b) => b.observedAt.localeCompare(a.observedAt) || a.commodity.localeCompare(b.commodity, "id") || a.province.localeCompare(b.province, "id"));
    return { rows, commodities, latestDate, regionCount: new Set(rows.filter((row) => row.observedAt === latestDate).map((row) => row.regionId)).size, error: rows.length === 0 };
  } catch {
    return { rows: [], commodities: [], latestDate: "", regionCount: 0, error: true };
  }
}

export async function getBapanasPrices(): Promise<{ rows: PriceObservation[]; error: boolean }> {
  const { rows, error } = await getBapanasDashboard();
  return { rows, error };
}
