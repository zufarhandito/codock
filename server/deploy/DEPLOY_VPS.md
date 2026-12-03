# Deploying `codock-server` to Ubuntu 24 VPS (Jakarta)

Panduan deployment ringan & aman untuk VPS **1 vCPU / 2 GB RAM / Ubuntu 24.04** (`191.222.39.246:20122`) berdampingan dengan service `streamlit` (port `8501`) tanpa mengganggu resource satu sama lain.

---

## 1. Prinsip Keamanan & Resource Guard
- **Jangan pernah compile Rust di VPS 2 GB RAM** — gunakan artifact binary Linux x64 hasil build GitHub Actions (`.github/workflows/server_build.yml`) lalu upload ke `/opt/codock-server/codock-server`.
- **Port Isolation:** `codock-server` hanya bind di `127.0.0.1:8080` (aman, tidak menyentuh `8501` milik Streamlit).
- **RAM Cap:** `systemd` membatasi server maksimal `128 MB` (`MemoryMax=128M`; pemakaian aktual normal `< 25 MB`).
- **Ephemeral Chat:** Semua pesan chat room disimpan **100% di RAM** dan terhapus permanen saat room kosong/ditutup. SQLite (`codock_mp.db`) hanya mencatat profil pemain + tier + tabel persiapan Derby.

---

## 2. Langkah Deploy Pertama Kali di VPS

```bash
# 1. Masuk ke VPS
ssh -p 20122 root@191.222.39.246

# 2. Siapkan folder kerja
mkdir -p /opt/codock-server/data
```

Upload binary `codock-server` (hasil GitHub Actions `codock-server-linux-x64`) dan file systemd dari komputer lokal:

```powershell
scp -P 20122 .\codock-server root@191.222.39.246:/opt/codock-server/codock-server
scp -P 20122 .\server\deploy\codock-server.service root@191.222.39.246:/etc/systemd/system/codock-server.service
```

Aktifkan service di VPS:

```bash
chmod +x /opt/codock-server/codock-server
systemctl daemon-reload
systemctl enable --now codock-server
systemctl status codock-server

# Cek healthcheck lokal
curl -s http://127.0.0.1:8080/health
# Expected: {"status":"ok","service":"codock-server","protocol_version":1,...}
```

---

## 3. Publikasi Aman via Cloudflare Tunnel (`wss://`) — Gratis & Anti-DDoS

Dengan Cloudflare Tunnel, IP asli VPS tetap tersembunyi dan WebSocket otomatis mendapat TLS (`wss://mp.domainkamu.com/ws`):

```bash
# Install cloudflared di Ubuntu 24
curl -L --output cloudflared.deb https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-amd64.deb
dpkg -i cloudflared.deb
rm cloudflared.deb

# Opsi A — Quick Tunnel (langsung dapat URL https://*.trycloudflare.com untuk uji coba instan!)
cloudflared tunnel --url http://127.0.0.1:8080

# Opsi B — Named Tunnel permanen (pakai domain Cloudflare sendiri, misal mp.codock.app)
cloudflared tunnel login
cloudflared tunnel create codock-mp
cloudflared tunnel route dns codock-mp mp.domainkamu.com
```

Contoh `/etc/cloudflared/config.yml` untuk Named Tunnel:
```yaml
tunnel: <TUNNEL-UUID>
credentials-file: /root/.cloudflared/<TUNNEL-UUID>.json

ingress:
  - hostname: mp.domainkamu.com
    service: http://127.0.0.1:8080
  - service: http_status:404
```

Jalankan sebagai service permanen:
```bash
cloudflared service install
systemctl enable --now cloudflared
```

Setelah aktif, masukkan `wss://mp.domainkamu.com/ws` di tab **WORLD → PARTY → Server URL** pada desktop client Codock!

---

## 4. Pemeliharaan & Update Binary

```bash
# Update binary tanpa kehilangan SQLite data
scp -P 20122 .\codock-server root@191.222.39.246:/opt/codock-server/codock-server.new
ssh -p 20122 root@191.222.39.246 "mv /opt/codock-server/codock-server.new /opt/codock-server/codock-server && chmod +x /opt/codock-server/codock-server && systemctl restart codock-server"

# Lihat log real-time
ssh -p 20122 root@191.222.39.246 "journalctl -u codock-server -f"
```
