"use client";
import Link from "next/link";
import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import { authApi, type SessionUser } from "@/lib/api";

export function AccountNav() {
  const [user, setUser] = useState<SessionUser | null>(null);
  const router = useRouter();
  useEffect(() => { authApi.me().then(setUser).catch(() => setUser(null)); }, []);
  async function logout() { try { await authApi.logout(); } finally { setUser(null); router.refresh(); } }
  if (!user) return <Link className="login-link rounded-sm transition-colors hover:text-leaf focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-focus" href="/login">Masuk</Link>;
  const roleLabel = user.role === "farmer" ? "Petani" : ["administrator", "super_administrator"].includes(user.role) ? "Admin" : user.role === "verifier" ? "Verifikator" : "Publik";
  const dashboard = user.role === "farmer" ? "/petani" : ["administrator", "super_administrator", "verifier"].includes(user.role) ? "/admin" : "/harga-pangan";
  return <span className="account-nav inline-flex items-center gap-3 text-sm text-brand"><Link className="font-semibold transition-colors hover:text-leaf focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-focus" href={dashboard}>{user.display_name} · {roleLabel}</Link><button className="rounded-sm underline underline-offset-4 transition-colors hover:text-leaf focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-focus" type="button" onClick={logout}>Keluar</button></span>;
}
