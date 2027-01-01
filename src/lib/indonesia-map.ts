import provinceGeoJson from "../../public/data/indonesia-provinces.json";

type Position = [number, number, ...number[]];
type PolygonCoordinates = Position[][];
type ProvinceFeature = {
  properties: { PROVINSI?: string };
  geometry: { type: "Polygon" | "MultiPolygon"; coordinates: PolygonCoordinates | PolygonCoordinates[] };
};

const geoJson = provinceGeoJson as unknown as { features: ProvinceFeature[] };
const project = ([longitude, latitude]: Position) => [45 + (longitude - 95) * 17.6, (6 - latitude) * 25.4] as const;
const point = (position: Position) => {
  const [x, y] = project(position);
  return `${x.toFixed(1)},${y.toFixed(1)}`;
};

function ringPath(ring: Position[]) {
  if (!ring.length) return "";
  return `M${point(ring[0])}${ring.slice(1).map((position) => `L${point(position)}`).join("")}Z`;
}

export function getIndonesiaProvincePaths() {
  return geoJson.features.flatMap((feature) => {
    const name = feature.properties.PROVINSI?.trim();
    if (!name) return [];
    const polygons = feature.geometry.type === "Polygon"
      ? [feature.geometry.coordinates as PolygonCoordinates]
      : feature.geometry.coordinates as PolygonCoordinates[];
    const path = polygons.flatMap((polygon) => polygon.map(ringPath)).filter(Boolean).join("");
    return path ? [{ name, path }] : [];
  });
}
