import { AuthForm } from "@/components/auth/auth-form";
import type { Metadata } from "next";

export const metadata: Metadata = { 
    title: "Daftar — PANGANUSA", robots: 
    { index: false, follow: false } 
};
export default function RegisterPage() { 
    return <AuthForm mode="register"/>; 
}
