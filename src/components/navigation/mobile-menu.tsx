"use client";
import { useState } from "react";
import Link from "next/link";
import { Menu, X } from "lucide-react";
import { AccountNav } from "@/components/auth/account-nav";
import { siteNavItems, type SiteNavKey } from "@/components/navigation/site-nav";

export function MobileMenu({ activeKey }: { activeKey: SiteNavKey }) {
  const [open, setOpen] = useState(false);
  return <div className="mobile-menu">
    <button className="menu-toggle" type="button" aria-label={open ? "Tutup menu" : "Buka menu"} aria-expanded={open} onClick={() => setOpen((value) => !value)}>{open ? <X/> : <Menu/>}</button>
    {open && <nav className="mobile-panel" aria-label="Navigasi utama">
      {siteNavItems.map((item) => <Link key={item.key} className={item.key === activeKey ? "active" : undefined} aria-current={item.key === activeKey ? "page" : undefined} href={item.href} onClick={() => setOpen(false)}>{item.label}</Link>)}
      <AccountNav/>
      <Link className="button button-primary mobile-cta" href="/harga-pangan" onClick={() => setOpen(false)}>Jelajahi harga</Link>
    </nav>}
  </div>;
}
