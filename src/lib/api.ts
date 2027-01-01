export type ApiEnvelope<T> = { success: true; message: string; data: T };
export type SessionUser = { id: number; email: string; display_name: string; role: string };

export class ApiError extends Error {
  constructor(message: string, readonly status: number, readonly code?: string) {
    super(message);
    this.name = "ApiError";
  }
}

const baseUrl = (process.env.NEXT_PUBLIC_API_BASE_URL ?? "http://localhost:8080").replace(/\/$/, "");

export async function apiRequest<T>(path: string, init: RequestInit = {}): Promise<T> {
  let response: Response;
  try {
    response = await fetch(`${baseUrl}/api/v1${path}`, {
      ...init,
      credentials: "include",
      headers: { Accept: "application/json", ...(init.body ? { "Content-Type": "application/json" } : {}), ...init.headers },
      cache: "no-store",
    });
  } catch {
    throw new ApiError("Backend PANGANUSA tidak dapat dijangkau. Pastikan backend berjalan.", 0, "NETWORK_ERROR");
  }
  const body = await response.json().catch(() => null) as (ApiEnvelope<T> | { message?: string; error?: { code?: string } }) | null;
  if (!response.ok) throw new ApiError(body?.message ?? "Permintaan gagal.", response.status, body && "error" in body ? body.error?.code : undefined);
  if (!body || !("data" in body)) throw new ApiError("Respons backend tidak sesuai format API.", response.status, "INVALID_RESPONSE");
  return body.data;
}

export const authApi = {
  register: (input: { email: string; display_name: string; password: string }) => apiRequest<{ registered: boolean; role: string }>("/auth/register", { method: "POST", body: JSON.stringify(input) }),
  login: (input: { email: string; password: string }) => apiRequest<SessionUser>("/auth/login", { method: "POST", body: JSON.stringify(input) }),
  me: () => apiRequest<SessionUser>("/auth/me"),
  logout: () => apiRequest<{ logged_out: boolean }>("/auth/logout", { method: "POST" }),
};
