export const siteNavItems = [
  { key: "home", label: "Beranda", href: "/" },
  { key: "prices", label: "Harga Pangan", href: "/harga-pangan" },
  { key: "chain", label: "Rantai Harga", href: "/rantai-harga" },
  { key: "map", label: "Peta Harga", href: "/peta-harga" },
  { key: "report", label: "Laporkan Harga", href: "/laporan-harga" },
  { key: "about", label: "Tentang Kami", href: "/#tentang" },
] as const;

export type SiteNavKey = typeof siteNavItems[number]["key"];
