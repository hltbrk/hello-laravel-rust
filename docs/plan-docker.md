# Bölüm 4 — Docker Compose, PostgreSQL, Redis (Coolify uyumlu)

## Bu dosya ne?

Mevcut "Hello Laravel Rust / Selam Duvarı" projesinin devamı. Yeni istekler:

1. Proje **docker compose** ile tek komutla ayağa kalkmalı.
2. Uygulama **PostgreSQL** ve **Redis** kullanmalı — ama zorlama değil, her birinin gerçek bir görevi olsun.
3. Proje **Coolify uyumlu** olmalı. Coolify kurulmayacak; compose dosyası Coolify'da
   değişiklik gerektirmeden deploy edilebilecek şekilde yazılacak.

Önceki aşamaların planı: `docs/gelistirme-plani.md`. Oradaki **çalışma kuralları aynen geçerli**:
her seferinde tek aşama → önce ne yapacağını ve hangi kavramı gösterdiğini anlat → küçük kod
değişikliği → önemli satırları açıkla → bana test komutu ver → 1-2 cümlelik "sunumda nasıl
anlatırım" özeti → **dur, "devam" demimi bekle**. Açıklamalar Türkçe, teknik terimler İngilizce.
**API uydurma**: Laravel Rust beta (0.x); bir API'yi kullanmadan önce dokümanı kontrol et.
Docker/Coolify tarafında da aynı: emin olmadığın bir ayarı dokümandan doğrula.
**Commit/push yapma**, ben yapacağım.

## Ortam

- macOS, Apple Silicon. Docker Desktop kurulu.
- Çalışmaya başlamadan önce yeni bir branch: `git checkout -b docker-postgres-redis`

## Dokümantasyon

- Laravel Rust Deployment: https://laravel.com/rust/docs/deployment
- Laravel Rust Redis: https://laravel.com/rust/docs/redis
- Laravel Rust Database / Configuration / Cache / Session / Queues / Testing sayfaları (aynı sitede)
- Laravel Rust Service Container (trait contracts): https://laravel.com/rust/docs/container#trait-contracts
- Docker Compose: https://docs.docker.com/compose/
- Coolify dokümanı (Docker Compose build pack): https://coolify.io/docs

---

## Aşama 16 — Docker kavramları ve hedef mimari  *(kod yok)*

- Bana kısaca hatırlat: image, container, Dockerfile, multi-stage build, compose, service,
  volume, network, healthcheck, `depends_on` koşulları.
- Hedef mimariyi tarif et: `app` (Laravel Rust binary), `postgres`, `redis`, `migrate`
  (tek seferlik), gerekiyorsa `queue` worker. Hangi container hangisine nasıl bağlanıyor
  (compose network'ünde servis adı = hostname, ör. `postgres:5432`, `redis:6379`).
- Neden `localhost` container içinde işe yaramaz, neden `SERVER_HOST=0.0.0.0` gerekir
  (deployment dokümanında var), neden `APP_KEY` image'a gömülmez.

## Aşama 17 — PostgreSQL'e geçiş  *(Kavram: veritabanından bağımsız model/migration)*

- `Cargo.toml`: `database-sqlite` → `database-postgres` (ikisinin birlikte açılabilip
  açılamayacağını dokümandan kontrol et; gerek yoksa sadece postgres).
- Lokal geliştirme için önce **sadece veritabanını** Docker'da çalıştır:
  `compose.yaml`'a şimdilik yalnızca `postgres` servisi (volume + healthcheck) ekle,
  `docker compose up -d postgres`. Uygulama yine `laravel dev` ile Mac'te çalışsın.
- `.env` / `.env.example`: `DB_CONNECTION=postgres`, `DATABASE_URL=postgres://…@127.0.0.1:5432/…`.
- `laravel migrate` → mevcut migration'lar Postgres'te de çalışıyor mu göster.
- Göster: model ve migration kodunda **hiçbir değişiklik gerekmedi** (gerektiyse nedenini açıkla).
- `cargo test` testlerin Postgres'e karşı nasıl çalıştığını dokümandan kontrol et ve çalıştır.

## Aşama 18 — Redis: sayaç  *(Kavram: process'ler arası paylaşılan state + trait contract)*

Gerçek ihtiyaç: Şu an `Greeter`'ın sayacı `AtomicU64` — process yeniden başlayınca sıfırlanıyor
ve her process/container'ın kendi sayacı var. Docker'da birden fazla container olunca bu bozulur.
Redis bunu çözer.

- `compose.yaml`'a `redis` servisi ekle (healthcheck ile), `docker compose up -d redis`.
- Sayacı bir **trait contract** arkasına al (container dokümanındaki `dyn Trait` + `singleton_as`):
  ör. `trait GreetingCounter { async fn increment(..); async fn total(..); }`
  - `RedisCounter`: `laravel::redis::incr` / `get` kullanır (dokümandaki API).
  - `MemoryCounter`: eski `AtomicU64` mantığı — testlerde kullanılır.
- Uygulama `RedisCounter`'ı register etsin; testler `swap_as` ile `MemoryCounter` versin.
- Handler'lar ve `/api/stats` bu değişiklikten nasıl etkilendi, göster (async + `Result` olabilir).
- Açıkla: `AtomicU64` → **tek process içinde** paylaşım; Redis → **process'ler / container'lar
  arası** paylaşım ve restart'ta kalıcılık. Bu, README'deki "bilinen not"u çözüyor.
- Test: sayacı artır, `docker compose restart` veya `laravel dev`'i yeniden başlat, `/api/stats`
  sayacın korunduğunu göstersin. `redis-cli` ile anahtarı göster
  (`docker compose exec redis redis-cli GET …`).

## Aşama 19 — Redis: session ve cache  *(Kavram: driver değiştirmek = config değiştirmek)*

- Session ve cache'i Redis'e taşı (`SESSION_DRIVER`, `CACHE_STORE` değerlerini session/cache
  dokümanından doğrula). Queue'yu taşımaya gerek var mı, tartış; gereksizse taşıma.
- Göster: kodda değişiklik yok, sadece `.env`. `redis-cli KEYS *` ile session anahtarlarını göster.
- Açıkla: neden çok container'lı ortamda session'ın paylaşılan bir yerde olması gerekir.

## Aşama 20 — Dockerfile  *(Kavram: multi-stage build, küçük runtime image)*

- `.dockerignore`: `target/`, `node_modules/`, `.env`, `storage/app/*` (sqlite dosyaları),
  `.git/` vb.
- Multi-stage `Dockerfile`:
  1. **frontend** stage (node): `npm ci && npm run build` → `public/build/`
  2. **build** stage (rust): `cargo build --release` (bağımlılık katmanı cache'lensin;
     BuildKit cache mount kullanılabilir — açıkla)
  3. **runtime** stage (slim debian vb.): sadece binary + `public/` + `resources/views/` +
     `storage/` (deployment dokümanındaki "What goes on the server" listesi), non-root user,
     `SERVER_HOST=0.0.0.0`, `SERVER_PORT=8000`, `EXPOSE 8000`, image içinde `/up` healthcheck.
- Binary adı `Cargo.toml`'daki paket adıdır; dokümandaki gibi `./<binary> migrate --force` ve
  `./<binary> queue:work` aynı binary ile çalışır.
- Test: `docker build -t hello-laravel .` ve image boyutunu göster (`docker images`).
- Not: ilk release build Mac'te uzun sürebilir; neden uzun sürdüğünü ve cache'in nasıl
  kısalttığını açıkla.

## Aşama 21 — compose.yaml: her şey tek komutla  *(Kavram: servis orkestrasyonu)*

- Servisler:
  - `postgres` (named volume, healthcheck `pg_isready`)
  - `redis` (healthcheck `redis-cli ping`)
  - `migrate`: app image'ı ile `migrate --force` çalıştırıp çıkar;
    `depends_on: postgres: condition: service_healthy`
  - `app`: `depends_on` → `migrate: condition: service_completed_successfully`,
    `redis: condition: service_healthy`; port `8000:8000`; healthcheck `/up`
  - `queue` worker: sadece gerçekten queue kullanılıyorsa (yoksa ekleme ve nedenini söyle)
- Ortam değişkenleri: compose'da `DATABASE_URL=postgres://…@postgres:5432/…`,
  `REDIS_URL=redis://redis:6379`, `APP_ENV`, `APP_DEBUG`, `APP_KEY` (gizli değerler
  `.env`'den okunsun, repoya girmesin; `.env.example`'da örnekleri olsun).
- Test: `docker compose up --build` → `http://localhost:8000/wall` çalışıyor, mesaj bırak,
  `docker compose down` + tekrar `up` → mesajlar (Postgres volume) ve sayaç (Redis) duruyor.
- `docker compose ps` ile servislerin healthy olduğunu göster.

## Aşama 22 — CI  *(Kavram: testler gerçek servislerle)*

- `.github/workflows/ci.yml`: Rust job'ına `postgres` ve `redis` service'leri ekle,
  env'leri güncelle. İstersen bir job daha: `docker build` başarılı mı.
- Yerelde `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
  `npm run types:check`, `npm run check`, `npm run build` hepsi geçmeli.

## Aşama 23 — Coolify uyumluluğu  *(kurulum YOK, sadece uyum kontrolü)*

Coolify kurmayacağız. Amaç: `compose.yaml` bir gün Coolify'ın **Docker Compose build pack**'i
ile GitHub reposundan deploy edilmek istenirse değişiklik gerektirmeden çalışsın.

- Coolify'ın Docker Compose dokümanını oku (https://coolify.io/docs — "Docker Compose" build pack)
  ve compose dosyamızı ona göre kontrol et. Özellikle:
  - Bütün ayarlar **ortam değişkenlerinden** gelsin (Coolify env'leri kendi arayüzünden verir);
    gizli değer compose dosyasına yazılmasın.
  - Mac'e özel **bind mount** (ör. `./storage:/app/storage`) olmasın; kalıcı veri **named volume**'da.
  - Her servisin **healthcheck**'i olsun; `app`'in healthcheck'i `/up`.
  - Port/domain: Coolify kendi proxy'siyle (Traefik) yönlendirdiği için host port bağlamanın
    gerekip gerekmediğini dokümandan kontrol et; lokalde `8000:8000` kalabilir, Coolify'da
    nasıl ele alınacağını README'ye not düş.
  - Image build'i repodaki `Dockerfile` ile yapılabiliyor olsun (önceden build edilmiş image'a bağımlılık yok).
- Uyumsuz bir şey bulursan düzelt, bulamazsan "neden uyumlu" olduğunu maddeler halinde açıkla.
- Hiçbir şey kurma.

## Aşama 24 — Kapanış

- README güncelle: "Docker ile çalıştırma" bölümü (tek komut), mimari (servisler ve görevleri),
  PostgreSQL ve Redis'in projede **neden** kullanıldığı, Coolify'da deploy için notlar.
- Kavram → Dosya tablosuna yeni satırlar: `Dockerfile`, `compose.yaml`, `RedisCounter`,
  `GreetingCounter` trait'i, session/cache driver.
- 3-5 dakikalık ek sunum notları: "SQLite + bellek → Postgres + Redis + Docker" geçişinin hikâyesi.

---

## Hedef kavram haritası (yeni)

| Özellik | Kavram | Dosya |
|---|---|---|
| Postgres | Veritabanından bağımsız model/migration | `Cargo.toml`, `.env`, `compose.yaml` |
| `GreetingCounter` + `RedisCounter` | Trait contract, `singleton_as`, `swap_as` | `src/services/…` |
| Sayaç Redis'te | Process/container'lar arası paylaşılan state | `src/services/…` |
| Session/cache Redis'te | Driver = config | `.env` |
| `Dockerfile` | Multi-stage build | `Dockerfile`, `.dockerignore` |
| `compose.yaml` | Servisler, healthcheck, `depends_on`, volume | `compose.yaml` |
| Coolify uyumu | Env'den ayar, named volume, healthcheck | `compose.yaml`, `README.md` |
