const photos = {
  rice: "https://images.unsplash.com/photo-1586201375761-83865001e31c?auto=format&fit=crop&w=480&q=80",
  chili: "https://images.unsplash.com/photo-1583637113765-1d46854b606f?auto=format&fit=crop&w=480&q=80",
  vegetables: "https://images.unsplash.com/photo-1540420773420-3366772f4999?auto=format&fit=crop&w=480&q=80",
  alliums: "https://images.unsplash.com/photo-1599766890954-d8bd781481e4?auto=format&fit=crop&w=480&q=80",
  meat: "https://images.unsplash.com/photo-1613454320437-0c228c8b1723?auto=format&fit=crop&w=480&q=80",
  eggs: "https://images.unsplash.com/photo-1701252776710-d81bfd7a5806?auto=format&fit=crop&w=480&q=80",
  oil: "https://images.unsplash.com/photo-1676751926100-ae4228ba0da4?auto=format&fit=crop&w=480&q=80",
  sugar: "https://images.unsplash.com/photo-1581441363689-1f3c3c414635?auto=format&fit=crop&w=480&q=80",
};

function photoFor(name: string) {
  const commodity = name.toLowerCase();
  if (commodity.includes("beras")) return photos.rice;
  if (commodity.includes("cabai") || commodity.includes("cabe")) return photos.chili;
  if (commodity.includes("bawang")) return photos.alliums;
  if (commodity.includes("daging")) return photos.meat;
  if (commodity.includes("telur")) return photos.eggs;
  if (commodity.includes("minyak")) return photos.oil;
  if (commodity.includes("gula")) return photos.sugar;
  return photos.vegetables;
}

export function FoodPhoto({ name, className = "" }: { name: string; className?: string }) {
  return <span className={`food-photo ${className}`} role="img" aria-label={`Foto ${name}`} style={{ backgroundImage: `url("${photoFor(name)}")` }} />;
}
