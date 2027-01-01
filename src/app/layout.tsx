import type { Metadata } from "next";
import "./globals.css";
export const metadata: Metadata = { title: "PANGANUSA — Harga Pangan Lebih Terbuka", description: "Kenali harga pangan Indonesia dari tingkat petani hingga konsumen. Bandingkan pasar dan pahami pergerakan harga dengan informasi yang lebih transparan." };
export default function RootLayout({ children }: LayoutProps<"/">) { return <html lang="id"><body className="min-h-screen bg-background font-sans text-foreground antialiased">{children}</body></html>; }
