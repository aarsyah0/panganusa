import { AccountNav } from "@/components/auth/account-nav";
import { MobileMenu } from "@/components/navigation/mobile-menu";
import { siteNavItems, type SiteNavKey } from "@/components/navigation/site-nav";
import { ArrowRight, Sprout } from "lucide-react";
import Link from "next/link";

export function Brand() {
  return <Link className="wordmark" href="/" aria-label="PANGANUSA, beranda"><span className="brand-mark"><Sprout size={21}/></span><span>PANGAN<span>USA</span><small>HARGA PANGAN INDONESIA</small></span></Link>;
}

export function SiteHeader({ activeKey }: { activeKey: SiteNavKey }) {
  return <header className="site-header"><div className="header-inner">
    <Brand/>
    <nav className="desktop-nav" aria-label="Navigasi utama">{siteNavItems.map((item) => <Link key={item.key} className={item.key === activeKey ? "active" : undefined} aria-current={item.key === activeKey ? "page" : undefined} href={item.href}>{item.label}</Link>)}</nav>
    <div className="header-actions"><span className="site-header-account"><AccountNav/></span><Link className="button button-primary header-cta" href="/harga-pangan">Jelajahi harga <ArrowRight size={15}/></Link><MobileMenu activeKey={activeKey}/></div>
  </div></header>;
}
