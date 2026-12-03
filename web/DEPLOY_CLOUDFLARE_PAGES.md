# Deploy Website Codock (`web/`) ke Cloudflare Pages (`distnc.my.id`)

**0 MB RAM di VPS • 100% Gratis • Auto-Deploy tiap `git push` • CDN Global + SSL Otomatis**

---

## Langkah 1 — Buat Project Cloudflare Pages (2 Menit)
1. Login ke [dash.cloudflare.com](https://dash.cloudflare.com).
2. Menu kiri: **Workers & Pages → Create → Pages → Connect to Git**.
3. Pilih repository **`zufarhandito/codock`**.
4. Isi konfigurasi build:
   - **Project name:** `codock-web`
   - **Production branch:** `main`
   - **Framework preset:** `Astro`
   - **Root directory (path):** `web`
   - **Build command:** `npm run build`
   - **Build output directory:** `dist`
5. Klik **Save and Deploy** → tunggu ~45 detik sampai status **Success**!

---

## Langkah 2 — Pasang Custom Domain `distnc.my.id` (30 Detik)
1. Di halaman project `codock-web` → buka tab **Custom domains → Set up a custom domain**.
2. Ketik **`distnc.my.id`** → klik **Continue → Activate domain**.
3. Cloudflare otomatis menambahkan DNS record untuk `distnc.my.id` dan menerbitkan sertifikat HTTPS dalam 1–2 menit!
   *(Subdomain `codock.distnc.my.id` tetap mengarah ke Cloudflare Tunnel VPS kamu untuk WebSocket multiplayer `wss://codock.distnc.my.id/ws` tanpa bentrok!)*

---

## Pengembangan Lokal
```powershell
cd d:\projects\codock\web
npm install
npm run dev      # http://localhost:4321
npm run build    # Hasil statis di web/dist/
```
