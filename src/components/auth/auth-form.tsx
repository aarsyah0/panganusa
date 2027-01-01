"use client";

import { ApiError, authApi } from "@/lib/api";
import { ArrowRight, BarChart3, Check, Eye, EyeOff, LockKeyhole, Mail, ShieldCheck, Sprout, TrendingUp, UserRound } from "lucide-react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { useState, type FormEvent } from "react";

export function AuthForm({ mode }: { mode: "login" | "register" }) {
  const isRegister = mode === "register";
  const router = useRouter();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [success, setSuccess] = useState("");
  const [showPassword, setShowPassword] = useState(false);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setBusy(true); setError(""); setSuccess("");
    const form = new FormData(event.currentTarget);
    const email = String(form.get("email") ?? "");
    const password = String(form.get("password") ?? "");
    try {
      if (isRegister) {
        await authApi.register({ email, password, display_name: String(form.get("display_name") ?? "") });
        setSuccess("Akun berhasil dibuat. Silakan masuk menggunakan email dan kata sandi Anda.");
      } else {
        const user = await authApi.login({ email, password });
        const role = user.role.toLowerCase();
        router.push(role === "farmer" ? "/petani" : ["administrator", "super_administrator", "verifier"].includes(role) ? "/admin" : "/harga-pangan");
      }
    } catch (cause) {
      setError(cause instanceof ApiError ? cause.message : "Permintaan gagal. Coba lagi.");
    } finally { setBusy(false); }
  }

  return <main className={`auth-page${isRegister ? " auth-page-register" : ""}`}>
    <section className="auth-story" aria-label="Tentang PANGANUSA">
      <Link className="wordmark auth-brand" href="/"><span className="brand-mark"><Sprout size={21}/></span><span>PANGAN<span>USA</span><small>HARGA PANGAN INDONESIA</small></span></Link>
      <div className="auth-story-copy"><p className="auth-story-kicker"><span/>DATA PANGAN, LEBIH TERBUKA</p><h2>Kenali harga.<br/><em>Pahami pergerakan.</em></h2><p>Informasi harga pangan Indonesia dalam satu ruang yang membantu Anda mengambil keputusan dengan lebih percaya diri.</p>
        <div className="auth-insight"><div className="auth-insight-head"><span><BarChart3 size={17}/>RINGKASAN PASAR</span><span className="auth-live"><i/>TERBARU</span></div><div className="auth-insight-main"><span>Informasi dari berbagai wilayah</span><b>Lebih mudah dipahami</b></div><div className="auth-chart" aria-hidden="true"><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/><i/></div><div className="auth-insight-foot"><span><TrendingUp size={14}/>Pantau perubahan harga</span><span>Nasional</span></div></div>
        <div className="auth-benefits"><span><Check size={15}/>Data harga terkurasi</span><span><Check size={15}/>Akses sesuai peran Anda</span></div>
      </div>
      <div className="auth-story-footer"><span>MEMPERKUAT EKOSISTEM PANGAN INDONESIA</span><ShieldCheck size={16}/></div>
    </section>
    <section className="auth-panel"><div className="auth-card"><Link className="wordmark auth-brand auth-mobile-brand" href="/"><span className="brand-mark"><Sprout size={21}/></span><span>PANGAN<span>USA</span><small>HARGA PANGAN INDONESIA</small></span></Link><div className="auth-form-heading"><p className="eyebrow"><span className="eyebrow-line"/>{isRegister ? "GABUNG DENGAN PANGANUSA" : "AKSES AKUN PANGANUSA"}</p><h1>{isRegister ? "Buat akun Anda." : "Selamat datang kembali."}</h1><p className="auth-intro">{isRegister ? "Daftar untuk menyiapkan profil dan mengakses fitur sesuai peran akun Anda." : "Masuk ke akun Anda untuk melanjutkan."}</p></div>
      <form className="auth-form" onSubmit={submit}>{isRegister && <label className="auth-field"><span className="auth-label-row">Nama lengkap <span>SESUAI IDENTITAS</span></span><span className="auth-input-wrap"><UserRound size={17}/><input name="display_name" autoComplete="name" maxLength={160} placeholder="Nama lengkap Anda" required/></span><small>Gunakan nama yang mudah dikenali.</small></label>}<label className="auth-field"><span className="auth-label-row">Alamat email <span>EMAIL AKTIF</span></span><span className="auth-input-wrap"><Mail size={17}/><input name="email" type="email" autoComplete="email" maxLength={254} placeholder="nama@email.com" required/></span><small>Kami menggunakan email untuk mengenali akun Anda.</small></label><label className="auth-field"><span className="auth-label-row">Kata sandi <span><LockKeyhole size={12}/> PRIVAT</span></span><span className="auth-input-wrap auth-password-wrap"><LockKeyhole size={17}/><input name="password" type={showPassword ? "text" : "password"} autoComplete={isRegister ? "new-password" : "current-password"} minLength={isRegister ? 12 : undefined} placeholder="Masukkan kata sandi" required/><button className="auth-password-toggle" type="button" onClick={() => setShowPassword((shown) => !shown)} aria-label={showPassword ? "Sembunyikan kata sandi" : "Tampilkan kata sandi"} aria-pressed={showPassword}>{showPassword ? <EyeOff size={17}/> : <Eye size={17}/>}</button></span><small>{isRegister ? "Gunakan setidaknya 12 karakter." : "Pastikan Caps Lock tidak aktif."}</small></label>{error && <p className="auth-message error" role="alert">{error}</p>}{success && <p className="auth-message success" role="status">{success}</p>}<button className="button button-primary" type="submit" disabled={busy}>{busy ? "Memproses…" : isRegister ? "Buat akun" : "Masuk ke akun"}<ArrowRight size={16}/></button></form>
      {isRegister && <div className="auth-role-note"><b>Role akun baru: Publik</b><span>Daftar memberi akses ke fitur publik dan laporan harga. Untuk memakai ruang petani, hubungi pengelola agar akun diberi role Petani. Akses admin hanya diberikan oleh pengelola sistem.</span></div>}<p className="auth-switch">{isRegister ? "Sudah memiliki akun?" : "Belum memiliki akun?"} <Link href={isRegister ? "/login" : "/register"}>{isRegister ? "Masuk" : "Daftar"}</Link></p><p className="auth-privacy"><ShieldCheck size={15}/>Akun Anda diproses dengan aman oleh backend PANGANUSA.</p><Link className="auth-back" href="/">← Kembali ke beranda</Link></div></section>
  </main>;
}
