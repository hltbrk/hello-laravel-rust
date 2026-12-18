# Hello Laravel Rust — Selam Duvarı

Laravel Rust'ın (beta, `laravel-rust` 0.4.0) temel mimari kavramlarını öğrenmek için adım adım yazılmış küçük bir uygulama.
Uygulama bilerek küçük tutuldu: her özellik tek bir kavramı gösteriyor.
İkinci bölümde PostgreSQL, Redis ve Docker Compose'a taşındı; Coolify ile deploy edilebilecek şekilde yazıldı.

## Ne yapıyor?

- **Selamlama endpoint'leri:** `/hello`, `/hello/{name}`, `/hello/{lang}/{name}` düz metin selam döndürür.
  Dil URL'den (`tr` / `en`) ya da `Accept-Language` header'ından gelir; desteklenmeyen dil (`/hello/de/ali`) 404 olur.
- **Link listesi:** `/` uygulamadaki sayfaları (`/hello` sayfaları, Selam Duvarı `/wall` ve `/api/stats`)
  `route!` ile üretilmiş linklerle listeler.
- **İstatistik API'si:** `/api/stats` verilen selam ve duvardaki mesaj sayısını JSON olarak döndürür.
- **Selam Duvarı:** `/wall` Inertia + React sayfası. Ziyaretçiler isim, dil ve mesaj bırakır; herkes herkesin
  selamını görür. Header'daki "Duvarda N selam var" rozeti shared prop'tan gelir.

## Docker ile çalıştırma (tek komut)

Gereksinim: Docker Desktop. `.env` dosyasında `APP_KEY` ve `DB_PASSWORD` dolu olmalı: `.env`'i ve `APP_KEY`'i
"Geliştirme ortamında çalıştırma" bölümündeki ilk dört komutla oluştur (`key:generate` Redis'in açık olmasını ister).

```sh
docker compose up --build            # http://localhost:8000/wall (ilk build ~2 dk)
docker compose ps -a                 # app/postgres/redis (healthy), migrate Exited (0)
docker compose down                  # container'lar silinir; veriler volume'larda kalır
```

Docker'daki uygulama `production` modunda çalışır: `http://127.0.0.1:8000` değil `http://localhost:8000`
kullan (production'da yalnızca `APP_URL`'deki host'a yanıt verilir, diğerleri `400` alır).

## Mimari

| Servis | Image | Görevi |
|---|---|---|
| `app` | `Dockerfile` (multi-stage) | Laravel Rust binary'si; `:8000`, healthcheck `/up` |
| `migrate` | `app` ile aynı image | `migrate --force` çalıştırıp çıkar; `app` ancak bu başarıyla bitince başlar |
| `postgres` | `postgres:18-alpine` | Kalıcı veri: duvar mesajları (`pgdata` volume) |
| `redis` | `redis:8-alpine` | Paylaşılan state: selam sayacı, session, cache (`redisdata` volume, AOF açık) |

Başlama sırası: `postgres` healthy → `migrate` → (çıkış kodu 0 ve `redis` healthy) → `app`.
Container'lar birbirine servis adıyla bağlanır (`postgres:5432`, `redis:6379`). Queue worker yok: uygulama
henüz job dispatch etmiyor.

**Neden PostgreSQL?** SQLite tek bir dosya; birden fazla container aynı dosyayı paylaşamaz. Postgres ağ üzerinden
erişilen, eşzamanlı yazmaya uygun bir sunucu. Geçişte model ve migration kodu hiç değişmedi: ikisi de SQL değil,
schema builder ve query builder ile yazılmış.

**Neden Redis?**
- **Sayaç:** Selam sayacı eskiden bir `AtomicU64`'tü: process yeniden başlayınca sıfırlanıyor, her container kendi
  sayacını tutuyordu. Artık `GreetingCounter` trait'inin arkasında; uygulama Redis'teki atomik `INCR`'ı
  (`RedisCounter`), testler bellekteki `MemoryCounter`'ı kullanıyor.
- **Session ve cache:** İstek hangi container'a düşerse düşsün aynı session'ı (CSRF token'ı, flash mesajı) görmeli.
  Kodda değişiklik yok, yalnızca `SESSION_DRIVER=redis` ve `CACHE_STORE=redis`. Session `db0`'da, cache `db1`'de:
  `cache:clear` kimseyi oturumdan düşürmez.

## Geliştirme ortamında çalıştırma

Uygulama Mac'te `laravel dev` ile, Postgres ve Redis Docker'da çalışır.
Gereksinimler: Rust 1.99+, Node.js LTS, Docker Desktop, Laravel CLI (`curl -fsSL https://laravel.com/install.sh | sh`).

```sh
npm install                          # laravel new zaten yaptıysa gerekmez
cp .env.example .env
APP_KEY=placeholder docker compose up -d --wait postgres redis   # port'ları compose.override.yaml açar (yalnızca 127.0.0.1)
laravel key:generate                 # gerçek APP_KEY'i .env'e yazar
laravel migrate
laravel db:seed wall_messages        # opsiyonel: duvara iki örnek mesaj
laravel dev                          # http://127.0.0.1:8000
```

Sıra önemli: compose, `.env`'de `APP_KEY` boşsa `postgres` ve `redis`'i de başlatmaz (`${APP_KEY:?}`); `laravel key:generate`
ise uygulamayı boot ettiği için Redis'siz çalışmaz (bkz. Bilinen notlar). `APP_KEY=placeholder` yalnızca o tek komut için
bu döngüyü kırar ve hiçbir yere yazılmaz; gerçek anahtarı bir sonraki satır üretir.

`laravel dev` ile Docker'daki `app` aynı anda çalışmaz (ikisi de 8000 port'unu kullanır): `docker compose stop app`.

Denemek için:

```sh
curl http://127.0.0.1:8000/hello/tr/Ali                              # Merhaba, Ali!
curl -H "Accept-Language: tr" http://127.0.0.1:8000/hello/Ali         # Merhaba, Ali!
curl -i http://127.0.0.1:8000/hello/de/Ali                            # 404
curl http://127.0.0.1:8000/api/stats                                  # {"total_greetings":…,"total_messages":…}
curl -i http://127.0.0.1:8000/up                                      # 200
docker compose exec redis redis-cli GET greetings:total               # sayaç Redis'te
open http://127.0.0.1:8000/wall
```

Testler ve kontroller (testler Postgres ister; Redis istemez):

```sh
cargo test                           # 13 test: unit + application
cargo clippy --all-targets -- -D warnings
npm run types:check && npm run check
docker build -t hello-laravel .
```

CI (`.github/workflows/ci.yml`) aynı kontrolleri bir Postgres service container'ı ile çalıştırır ve image'ın
build olduğunu ayrı bir job'da doğrular.

## Coolify'da deploy (notlar)

`compose.yaml` Coolify'ın **Docker Compose** build pack'i ile değişiklik gerektirmeden deploy edilebilecek şekilde yazıldı
(Coolify kurulup denenmedi).

- **Ortam değişkenleri:** Coolify, compose'daki `${…}` değişkenlerini kendi arayüzünde açar. `APP_KEY` ve `DB_PASSWORD`
  `${VAR:?}` ile zorunlu: boşken Coolify deploy etmez. `APP_KEY` için `laravel key:generate --show`.
  `APP_URL`'yi domain'e çevir (ör. `https://selam.example.com`), yoksa production'da her istek `400` alır.
- **Domain ve port:** Host port'u yok; Coolify'da **Domains → Add domain**, servis `app`, iç port `8000`
  (ör. `https://selam.example.com:8000`; `:8000` yalnızca proxy'ye hangi container port'una gideceğini söyler).
- **Port'lar yalnızca yerelde:** `compose.override.yaml` sadece düz `docker compose up` ile birleştirilir.
  Coolify'ın bu dosyayı yüklemediği varsayıldı; dokümanı bunu açıkça söylemiyor.
- **HTTPS:** Coolify TLS'i kendi proxy'sinde sonlandırır; `src/app.rs`'teki `trust_proxies(["*"])` sayesinde
  üretilen link'ler `https://` ile başlar.
- **Veri:** Postgres ve Redis named volume'larda (`pgdata`, `redisdata`); bind mount yok.
- **`migrate` servisi:** Coolify'da `migrate` servisine `exclude_from_hc: true` eklenmeli (Coolify'ın compose
  editöründen), yoksa işini bitirip çıkan bu container uygulamanın sağlık durumunu etkileyebilir.
  `compose.yaml`'da değil, çünkü Docker Compose bu anahtarı tanımıyor ve yerelde `docker compose up` bozulur.

## Ekran görüntüsü

![Selam Duvarı](docs/wall.png)

## Benchmark

Yapılmadı. Ölçüm yapılacaksa debug build (`laravel dev`) değil, release build kullanılmalı
(`npm run build` + `cargo run --release`) ve makine, build ve endpoint bilgisi sonuçla birlikte yazılmalı.

## Kavram → Dosya

| Özellik | Kavram | Dosya |
|---|---|---|
| Uygulamanın tarifi ve açılışı | Lifecycle: build → register → validation → boot → request | `src/main.rs`, `src/app.rs` |
| `/hello` | Route, handler | `src/routes/web.rs`, `src/http/handlers/greetings.rs` |
| `/hello/{name}` | `Params<T>` extractor | `src/http/handlers/greetings.rs` |
| `/hello/{lang}/{name}` | Enum ile type validation → parse hatası 404 | `src/http/handlers/greetings.rs`, `src/services/greeter.rs` (`Lang`) |
| `GreetingCounter` | Trait contract (`dyn Trait`, `async-trait`), `#[singleton(as = dyn …)]`, `Inject<dyn T>` | `src/services/greeting_counter.rs` |
| `RedisCounter` | Process'ler / container'lar arası paylaşılan state, atomik `INCR` | `src/services/greeting_counter.rs` |
| `MemoryCounter` | Test için contract implementasyonu, `with_services` ile varsayılanı ezme | `src/services/greeting_counter.rs`, `src/testing.rs` |
| `detect_locale` | Middleware, Context, log'larda otomatik `locale` | `src/http/middleware/locale.rs`, `src/app.rs` |
| `/` link listesi | `route!` ile compile-time güvenli link | `src/http/handlers/greetings.rs` |
| `/api/stats` | `api` group (stateless, `/api` prefix), `Json<T>` | `src/routes/api.rs`, `src/http/handlers/stats.rs` |
| `booted` + `/up` | Fail-fast boot: açılışta Redis'e bir kez `total()`; Redis yoksa uygulama açılmaz, `/up` 200 dönmez | `src/app.rs`, `Dockerfile`, `compose.yaml` |
| `WallMessage` | Model, migration, enum kolon (`Enum` derive) | `src/models/wall_message.rs`, `database/migrations/…_create_wall_messages_table.rs` |
| `/wall` sayfası | Inertia, `inertia::render`, `props!`, React page | `src/http/handlers/wall_messages.rs`, `resources/js/pages/Wall/Index.tsx` |
| Selam formu | `Valid<T>`, `#[laravel::input(fills = …)]`, `#[validate(anyone)]`, CSRF, flash | `src/http/handlers/wall_messages.rs`, `resources/js/pages/Wall/Index.tsx` |
| "N selam var" rozeti | Shared prop (`inertia::lazy`), `#[laravel::once]` | `src/http/middleware/handle_inertia_requests.rs`, `src/models/wall_message.rs`, `resources/js/layouts/AppLayout.tsx` |
| Testler | Unit test, application test, contract swap (`app.swap_as`), Postgres'te paralel test DB kopyaları | `tests/`, `src/testing.rs` |
| PostgreSQL | Veritabanından bağımsız model/migration, driver = Cargo feature + URL | `Cargo.toml`, `.env.example`, `compose.yaml` |
| Session/cache Redis'te | Driver = config (`SESSION_DRIVER`, `CACHE_STORE`) | `.env.example`, `compose.yaml` |
| `Dockerfile` | Multi-stage build, BuildKit cache mount, non-root runtime image | `Dockerfile`, `.dockerignore` |
| `compose.yaml` | Servisler, healthcheck, `depends_on` koşulları, named volume, tek seferlik `migrate` | `compose.yaml`, `compose.override.yaml` |
| Proxy arkasında HTTPS | `trust_proxies`, `X-Forwarded-Proto`, trusted hosts (`APP_URL`) | `src/app.rs` |
| Coolify uyumu | Ayar ortamdan, zorunlu değişken (`${VAR:?}`), host port'u yok, named volume | `compose.yaml`, `README.md` |
| CI | Testler gerçek Postgres'e karşı, image build kontrolü | `.github/workflows/ci.yml` |
| Benchmark | — (yapılmadı) | — |

## Tek tip, dört yer: `Lang`

`src/services/greeter.rs`'teki `Lang` enum'u (`#[serde(rename_all = "lowercase")]`) aynı `"tr"` / `"en"` yazımıyla
dört yerde kullanılıyor: route parameter (`Params`), context değeri (`detect_locale`), form input'u (`Valid<T>`)
ve veritabanı kolonu (`WallMessage::lang`). Frontend'de karşılığı `type Lang = 'tr' | 'en'`.

## Bilinen notlar

- Selam sayacı Redis'te ve uygulama açılırken Redis'e bir kez bağlanmayı dener (`src/app.rs`, `booted`).
  Redis yoksa uygulama **hiç açılmaz**: `booting the application failed: the greeting counter can't reach its store
  (is Redis running?)`. Bu her komut için geçerli (`laravel migrate`, `laravel dev` dahil), bu yüzden compose'da
  `migrate` de Redis'i bekler. Testler etkilenmez: `src/testing.rs` sayacı `MemoryCounter` ile değiştirir.
- Redis açılıştan **sonra** düşerse uygulama çalışmaya devam eder ama `/hello…` ve duvara mesaj gönderme `500` döner
  (selamı sayamamak sessizce yutulmaz); `/up` ise 200 dönmeye devam eder, çünkü boot'tan sonra Redis'i kontrol etmez.
- Redis anahtarlarının (`greetings:total`) uygulama prefix'i yok; aynı Redis başka bir ortamla paylaşılacaksa
  `REDIS_DB` ile ayrılmalı.
- Starter'dan kalan `src/http/handlers/welcome.rs` ve `tests/welcome.rs` artık `/` sayfasını temsil etmiyor.

## Nasıl geliştirildi
Önce Laravel Rust dokümantasyonunun Architecture Concepts ve Routing bölümlerini okudum. Sonra yapay zekâyla bir öğrenme planı hazırladım (docs/gelistirme-plani.md). Kodu bir AI agent yazdı. Ben her aşamada ne yapılacağına karar verdim, açıklamaları okudum, kodu inceledim, çalıştırıp test ettim. Bazı kararlar benim: once'ı ilk aşamada zorlama olduğu için kullanmadım, gerçek bir ihtiyaç çıkınca ekledim. Ana sayfanın kafa karıştırdığını görüp düzelttim.
[docs/gelistirme-plani.md](docs/gelistirme-plani.md)
