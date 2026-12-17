# Hello Laravel Rust — Selam Duvarı

Laravel Rust'ın (beta, `laravel-rust` 0.4.0) temel mimari kavramlarını öğrenmek için adım adım yazılmış küçük bir uygulama.
Uygulama bilerek küçük tutuldu: her özellik tek bir kavramı gösteriyor.

## Ne yapıyor?

- **Selamlama endpoint'leri:** `/hello`, `/hello/{name}`, `/hello/{lang}/{name}` düz metin selam döndürür.
  Dil URL'den (`tr` / `en`) ya da `Accept-Language` header'ından gelir; desteklenmeyen dil (`/hello/de/ali`) 404 olur.
- **Link listesi:** `/` uygulamadaki sayfaları (`/hello` sayfaları, Selam Duvarı `/wall` ve `/api/stats`)
  `route!` ile üretilmiş linklerle listeler.
- **İstatistik API'si:** `/api/stats` verilen selam ve duvardaki mesaj sayısını JSON olarak döndürür.
- **Selam Duvarı:** `/wall` Inertia + React sayfası. Ziyaretçiler isim, dil ve mesaj bırakır; herkes herkesin
  selamını görür. Header'daki "Duvarda N selam var" rozeti shared prop'tan gelir.

## Çalıştırma

Gereksinimler: Rust 1.99+, Node.js LTS, Laravel CLI (`curl -fsSL https://laravel.com/install.sh | sh`).

```sh
npm install                          # laravel new zaten yaptıysa gerekmez
laravel migrate                      # SQLite: storage/app/database.sqlite
laravel db:seed wall_messages        # opsiyonel: duvara iki örnek mesaj
laravel dev                          # http://127.0.0.1:8000
```

Veritabanı PostgreSQL yerine **SQLite**: `Cargo.toml`'da `database-sqlite` feature'ı, `.env`'de
`DB_CONNECTION=sqlite` ve `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc`.

Denemek için:

```sh
curl http://127.0.0.1:8000/hello/tr/Ali                              # Merhaba, Ali!
curl -H "Accept-Language: tr" http://127.0.0.1:8000/hello/Ali         # Merhaba, Ali!
curl -i http://127.0.0.1:8000/hello/de/Ali                            # 404
curl http://127.0.0.1:8000/api/stats                                  # {"total_greetings":…,"total_messages":…}
curl -i http://127.0.0.1:8000/up                                      # 200
open http://127.0.0.1:8000/wall
```

Testler ve kontroller:

```sh
cargo test                           # 13 test: unit + application
cargo clippy --all-targets
npm run types:check && npm run check
```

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
| `Greeter` sayacı | Container, singleton (`#[singleton]`), `Inject<T>`, `AtomicU64` | `src/services/greeter.rs` |
| `detect_locale` | Middleware, Context, log'larda otomatik `locale` | `src/http/middleware/locale.rs`, `src/app.rs` |
| `/` link listesi | `route!` ile compile-time güvenli link | `src/http/handlers/greetings.rs` |
| `/api/stats` | `api` group (stateless, `/api` prefix), `Json<T>` | `src/routes/api.rs`, `src/http/handlers/stats.rs` |
| `booted` + `/up` | Lazy vs eager service, fail-fast boot, health check | `src/app.rs` |
| `WallMessage` | Model, migration, enum kolon (`Enum` derive) | `src/models/wall_message.rs`, `database/migrations/…_create_wall_messages_table.rs` |
| `/wall` sayfası | Inertia, `inertia::render`, `props!`, React page | `src/http/handlers/wall_messages.rs`, `resources/js/pages/Wall/Index.tsx` |
| Selam formu | `Valid<T>`, `#[laravel::input(fills = …)]`, `#[validate(anyone)]`, CSRF, flash | `src/http/handlers/wall_messages.rs`, `resources/js/pages/Wall/Index.tsx` |
| "N selam var" rozeti | Shared prop (`inertia::lazy`), `#[laravel::once]` | `src/http/middleware/handle_inertia_requests.rs`, `src/models/wall_message.rs`, `resources/js/layouts/AppLayout.tsx` |
| Testler | Unit test, application test, service swap (`app.swap`) | `tests/` |
| Benchmark | — (yapılmadı) | — |

## Tek tip, dört yer: `Lang`

`src/services/greeter.rs`'teki `Lang` enum'u (`#[serde(rename_all = "lowercase")]`) aynı `"tr"` / `"en"` yazımıyla
dört yerde kullanılıyor: route parameter (`Params`), context değeri (`detect_locale`), form input'u (`Valid<T>`)
ve veritabanı kolonu (`WallMessage::lang`). Frontend'de karşılığı `type Lang = 'tr' | 'en'`.

## Bilinen notlar

- `Greeter` sayacı bellekte tutulur: process yeniden başlayınca sıfırlanır ve her process'in (server, queue worker)
  kendi sayacı vardır. `total_messages` ise veritabanından gelir.
- Starter'dan kalan `src/http/handlers/welcome.rs` ve `tests/welcome.rs` artık `/` sayfasını temsil etmiyor.

## Nasıl geliştirildi
Önce Laravel Rust dokümantasyonunun Architecture Concepts ve Routing bölümlerini okudum. Sonra yapay zekâyla bir öğrenme planı hazırladım (docs/gelistirme-plani.md). Kodu bir AI agent yazdı. Ben her aşamada ne yapılacağına karar verdim, açıklamaları okudum, kodu inceledim, çalıştırıp test ettim. Bazı kararlar benim: once'ı ilk aşamada zorlama olduğu için kullanmadım, gerçek bir ihtiyaç çıkınca ekledim. Ana sayfanın kafa karıştırdığını görüp düzelttim.
[docs/gelistirme-plani.md](docs/gelistirme-plani.md)
