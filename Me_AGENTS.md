# Proje: "Hello Laravel Rust" — Öğrenme Odaklı Hello World+

## Bu dosya ne?

Bu dosya, bu projede benimle (geliştirici) çalışan yapay zekâ agent'ı için talimatları içerir.
Amaç sadece çalışan bir uygulama değil; **benim her satırı anlayıp başkalarına anlatabilmem.**
Uygulama küçük kalacak, ama her özelliği Laravel Rust'ın bir mimari kavramını gösterecek.

---

## Çalışma kuralları (agent için — ÖNEMLİ)

1. **Her seferinde tek bir aşama.** Aşağıdaki aşamaları sırayla yap. Bir aşama bitince **dur** ve
   benim "devam" dememi bekle. Asla birden fazla aşamayı tek seferde yapma.
2. **Her aşamada şu sırayı izle:**
   - **Önce:** Bu aşamada ne yapacağımızı ve hangi kavramı gösterdiğini 2-4 cümleyle anlat.
   - **Kod:** Değişiklikleri küçük tut. Hangi dosyaya ne eklediğini açıkça belirt.
   - **Sonra:** Önemli satırları tek tek açıkla ("bu satır şunu yapıyor, çünkü…").
     Neden bu yolu seçtiğini ve alternatifini (varsa) söyle.
   - **Test:** Benim çalıştıracağım komutu ve beklenen çıktıyı ver (ör. `curl` komutu).
   - **Anlatım cümlesi:** Bu aşamayı bir sunumda nasıl anlatabileceğime dair 1-2 cümlelik özet yaz.
3. **Dil:** Açıklamalar Türkçe olsun. Teknik kavramları **İngilizce bırak** (route, handler,
   middleware, singleton, container, context, extractor, trait, …). Kod yorumları İngilizce olabilir.
4. **API uydurma.** Laravel Rust beta (0.x) ve yeni; eğitim verin muhtemelen eski veya eksik.
   Bir Laravel API'si kullanmadan önce aşağıdaki dokümantasyon linklerinden ilgili sayfayı kontrol et.
   Emin olmadığın bir şey varsa bunu açıkça söyle, tahmin etme.
5. **Compile hatası olursa:** Hatayı düzeltmeden önce **sebebini** açıkla. Handler'larda
   "this function can't handle requests" hatası alırsan geçici olarak
   `#[laravel::routing::debug_handler]` ekleyerek asıl sorunu bul.
6. **Yıkıcı komut yok.** Dosya silme, `git reset`, global kurulumlar vb. için önce bana sor.
7. Ben Rust'ı orta-başlangıç seviyesinde biliyorum (`async/await`, `Arc`, trait, `Result`/`?`
   hakkında temel fikrim var). Bunlar geçtiğinde kısaca hatırlat, ders anlatır gibi uzatma.

---

## Ortam

- macOS, Apple Silicon (M serisi). Rust kurulu.
- Gereksinimler (dokümana göre): Rust 1.99+ (`rustup update`), Node.js LTS, Git.
- Laravel CLI kurulumu: `curl -fsSL https://laravel.com/install.sh | sh` → yeni terminal aç →
  `laravel --version` çıktısı `Laravel CLI` ile başlamalı. (Herd veya eski Composer installer'ı
  varsa PATH çakışabilir: `which -a laravel` ile kontrol et.)
- Proje oluşturma: `laravel new hello-laravel --rust`
- Veritabanı: Bu proje DB'ye ihtiyaç duymuyor. Kurulumu basit tutmak için PostgreSQL yerine
  **SQLite** kullan: `Cargo.toml`'da `laravel-rust` üzerindeki `database-postgres` feature'ını
  `database-sqlite` ile değiştir; `.env`'de
  `DB_CONNECTION=sqlite` ve `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc`.
  Ardından `laravel migrate`.
- Çalıştırma: `laravel dev` → `http://127.0.0.1:8000`. Rust değişikliklerinde otomatik rebuild olur.

---

## Dokümantasyon (her aşamada ilgili olanı kontrol et)

- Lifecycle: https://laravel.com/rust/docs/lifecycle
- Service Container: https://laravel.com/rust/docs/container
- Context: https://laravel.com/rust/docs/context
- Routing: https://laravel.com/rust/docs/routing
- Handlers: https://laravel.com/rust/docs/handlers
- Middleware: https://laravel.com/rust/docs/middleware
- Responses: https://laravel.com/rust/docs/responses
- Logging: https://laravel.com/rust/docs/logging
- Installation: https://laravel.com/rust/docs/installation
- Validation: https://laravel.com/rust/docs/validation
- Inertia: https://laravel.com/rust/docs/inertia
- Models: https://laravel.com/rust/docs/models
- Migrations: https://laravel.com/rust/docs/migrations
- Testing: https://laravel.com/rust/docs/testing

---

## Aşamalar

### Aşama 0 — Kurulum ve iskeleti tanıma  *(Kavram: Lifecycle)*
- Projeyi oluştur, SQLite'a geçir, `laravel dev` ile çalıştır.
- Bana starter projenin yapısını gez: `src/main.rs`, `src/app.rs` (`configure`, `with_routing`,
  `with_middleware`, `with_services`, `booted`), `src/routes/web.rs` ve `api.rs`,
  `src/http/handlers/`, `src/http/middleware/`, `src/lib.rs`.
- Lifecycle'ı bu dosyalar üzerinden kısaca anlat: build → register → validation → boot →
  request (kernel → global middleware → router → group → route middleware → handler).
- `laravel route:list` çalıştır ve çıktıyı açıkla.

### Aşama 1 — Hello World  *(Kavram: route, handler)*
- `src/http/handlers/greetings.rs` adında yeni bir handler module oluştur
  (`src/http/handlers/mod.rs`'de `pub mod greetings;`).
- `GET /hello` → düz metin `"Hello World"` döndüren `greetings::index` handler'ı.
- Önce closure ile route yazmanın da mümkün olduğunu göster, sonra neden handler'ın tercih
  edildiğini açıkla (link üretimi, test, düzen).

### Aşama 2 — Route parameter  *(Kavram: `Params<T>` extractor)*
- `GET /hello/{name}` → `"Hello, {name}!"`.
- `Params(name): Params<String>` kullan. Extractor'ın handler çalışmadan önce nasıl
  oluşturulduğunu açıkla.

### Aşama 3 — Type ile validation  *(Kavram: parse hatası → 404)*
- `GET /hello/{lang}/{name}`; `lang` bir enum: `Lang { Tr, En }`,
  `#[derive(Deserialize)]` + `#[serde(rename_all = "lowercase")]`.
- `tr` → `"Merhaba, {name}!"`, `en` → `"Hello, {name}!"`.
- `/hello/de/ali` isteğinin **handler hiç çalışmadan** 404 döndüğünü göster ve neden olduğunu açıkla.
- Selamlama metnini üreten mantığı `Lang` üzerinde bir method olarak yaz (bir sonraki aşamada lazım olacak).

### Aşama 4 — Service ve singleton  *(Kavram: Container, `Inject<T>`, shared state)*
- `src/services/greeter.rs`: `Greeter` struct'ı; `greet(&self, lang, name) -> String` ve
  kaç selam verildiğini sayan `AtomicU64` field'ı. (`src/lib.rs`'de `pub mod services;` gerekir.)
- Önce `src/app.rs` içinde `with_services` + `app.singleton(...)` ile register et.
- Handler'ları `Inject<Greeter>` alacak şekilde güncelle.
- Açıkla: neden singleton? Neden `AtomicU64` (çünkü `&self`)? Neden request'e özel veri
  (ör. isim) field'a değil method argümanına gidiyor?
- Sonra aynı register'ı `#[singleton]` attribute'una taşı ve iki yöntemi karşılaştır.

### Aşama 5 — Middleware + Context + Logging  *(Kavram: middleware, context, log'lar)*
- `src/http/middleware/` altında `#[middleware]` ile bir `detect_locale` middleware'i yaz:
  `Accept-Language` header'ı `tr` ile başlıyorsa `"tr"`, değilse `"en"`;
  `laravel::context::add("locale", ...)` ile context'e ekle.
- `src/app.rs`'de `with_middleware` → `middleware.web(|web| web.append(...))` ile `web` group'una ekle.
- `GET /hello/{name}` artık dili context'ten (`context::get("locale")`) okusun.
- Handler'da `tracing::info!` ile bir log at; terminalde log satırının `locale` değerini
  otomatik taşıdığını göster.
- Açıkla: middleware'in `next.run(request)` öncesi/sonrası, onion modeli, context'in
  request bitince temizlenmesi. Neden global değil `web` group'u? (Context'e yazmak global'de
  de çalışırdı — burada tercih sebebini tartış.)
- Test: `curl -H "Accept-Language: tr" http://127.0.0.1:8000/hello/Ali`

### Aşama 6 — Handler referansıyla link üretimi  *(Kavram: `route!`)*
- `GET /` → mevcut sayfaların listesini döndüren bir handler; URL'ler `route!(...)` ile üretilsin
  (ör. `route!(greetings::show, "Ali")`). Düz metin yeterli.
- Bir handler'ın adını geçici olarak değiştirip compile hatasını göster, sonra geri al.
  Bunun PHP Laravel'deki route isimlerinden farkını açıkla.

### Aşama 7 — JSON API  *(Kavram: `web` vs `api` group, `Json<T>`)*
- `src/routes/api.rs`'ye `GET /stats` ekle (URL otomatik `/api/stats` olur).
- `#[derive(Serialize)]` bir `Stats { total_greetings: u64 }` struct'ını `Json(...)` ile döndür;
  değer `Inject<Greeter>`'daki sayaçtan gelsin.
- Açıkla: `api` group stateless (session/cookie/CSRF yok), `/api` prefix'i, aynı singleton'ın
  hem web hem api handler'larında paylaşılması.
- Test: birkaç `/hello/...` isteği at, sonra `curl http://127.0.0.1:8000/api/stats`.

### Aşama 8 — Fail-fast boot ve health  *(Kavram: lazy vs eager service, `/up`)*
- `src/app.rs`'de `booted` callback'inde `app.resolve::<Greeter>().await?` ile Greeter'ı boot
  sırasında oluştur. Lazy ve eager farkını açıkla.
- `/up` health route'unun ne yaptığını göster (`curl -i http://127.0.0.1:8000/up`).

---

## Bölüm 2 — "Selam Duvarı" (Inertia + React frontend)

Ziyaretçilerin adını, dilini ve kısa bir mesaj bırakıp herkesin selamlarını gördüğü bir sayfa.
Starter proje zaten Inertia + React + TypeScript + Tailwind ile geliyor; ayrı bir API yazmıyoruz.
Kural aynı: her aşamada dur, açıkla, onay bekle.

### Aşama 9 — Model ve migration  *(Kavram: model, migration, enum'u DB'de saklamak)*
- Migration (`database/migrations`, `make:migration` komutuyla) ile `greetings_wall` gibi bir tablo:
  `id`, `name`, `lang`, `message`, `created_at`. `laravel migrate` ile uygula.
- `src/models/` altında `#[model]` ile `WallMessage` modeli.
- `lang` kolonu için Aşama 3'teki `Lang` enum'unu **yeniden kullan** (dokümana göre text kolonda
  saklanması için `Enum` derive'ı gerekiyor — models sayfasından kontrol et).
- Açıkla: aynı `Lang` type'ı artık üç yerde iş görüyor: route parameter, form input, DB kolonu.
  Migration'ların neden kod olarak versiyonlandığını ve `migrations` tablosunu anlat.

### Aşama 10 — Inertia sayfası: listeleme  *(Kavram: `inertia::render`, `props!`, React page)*
- `GET /wall` → `inertia::render("Wall/Index", props! { messages })`, en yeni mesajlar üstte.
- `resources/js/pages/Wall/Index.tsx`: mesajları Tailwind ile kart olarak listele; her kartta
  isim, dil rozeti (TR/EN), mesaj ve Greeter'ın o dilde ürettiği selam.
- Prop'lar için TypeScript tipini elle yaz ve Rust struct'ıyla eşleştiğini göster.
- Açıkla: Inertia'nın ne olduğu (server-side routing + client-side React, ayrı API yok),
  ilk yüklemede HTML, sonraki gezinmelerde JSON gitmesi.

### Aşama 11 — Form, validation, flash  *(Kavram: `Valid<T>`, `#[laravel::input]`, CSRF, session flash)*
- Aynı sayfaya `useForm` ile bir form: `name`, `lang` (select), `message`.
- `POST /wall` → `greetings::store` benzeri bir handler; `#[laravel::input(fills = WallMessage)]`,
  `#[validate(anyone)]`, alanlarda ör. `required`, `max_length(50)` / `max_length(280)`.
- Başarılıysa `inertia::flash("toast", ...)` + `Redirect::back()`; sayfada toast göster.
- Göster: boş form gönderince handler **çalışmadan** hataların forma döndüğünü
  (Inertia `errors` prop'u otomatik doluyor) ve `lang=de` gibi bir değerin enum yüzünden reddedildiğini.
- Açıkla: access rule (`anyone`) neden zorunlu, `Valid<T>` neden son argüman olmak zorunda,
  `web` group'undaki CSRF'nin burada (Inertia ile) nasıl sessizce çalıştığı.

### Aşama 12 — Shared prop ve `#[laravel::once]`  *(Kavram: request-scoped memoization)*
- `HandleInertiaRequests`'in `share` method'una `totalMessages` adlı shared prop ekle
  (layout'ta/header'da "Duvarda N selam var" rozeti).
- Aynı sayı `/wall` sayfasında da gösterilsin. Sayıyı `#[laravel::once]` ile işaretli bir
  `message_count()` fonksiyonundan al → aynı request'te iki yerde kullanılsa da **tek query**.
- Bunu log'la veya query log'u ile kanıtla (once'lı ve once'suz farkı).
- Açıkla: bu neden cache değil (request bitince unutulur), hata da hatırlanır, `Clone` şartı.
- `/api/stats`'a `total_messages` alanını da ekle.

---

## Bölüm 3 — Kanıt

### Aşama 13 — Testler  *(Kavram: test, service swap)*
- Testing dokümanını kontrol et: https://laravel.com/rust/docs/testing
- Unit: `Greeter` doğru selamı üretiyor ve sayacı artırıyor.
- Application: `/hello/de/ali` → 404; `/api/stats` doğru JSON; boş form `POST /wall` → hata,
  geçerli form → kayıt oluşuyor.
- Mümkünse bir testte bir service'i fake ile değiştir (container sayfasındaki "swapping services").

### Aşama 14 (opsiyonel) — Benchmark  *(Kavram: neden hızlı?)*
- **Release build** ile çalıştır (dokümana göre `npm run build` + `cargo run --release`);
  `laravel dev` debug build olduğu için ölçüm için uygun değil.
- `oha` (macOS'ta Homebrew ile kurulabilir — kurmadan önce bana sor) ile `/hello/Ali` ve
  `/api/stats`'a yük bindir; req/s ve gecikme (p50/p99) sonuçlarını kaydet.
- Asıl önemli kısım: sonucu **Lifecycle, Container, Context** kavramlarıyla açıkla
  (tek boot, paylaşılan singleton'lar, request başına process değil Tokio task).
  Sayıları abartma; ölçüm koşullarını (makine, build, endpoint) dürüstçe yaz.

### Aşama 15 — Kapanış
- `README.md` yaz: proje ne yapıyor, nasıl çalıştırılır, ekran görüntüsü yeri, benchmark sonucu
  (varsa) ve aşağıdaki **"Kavram → Dosya"** tablosu.
- Bana 5 dakikalık bir sunum için kısa konuşma notları hazırla: önce mimari (Lifecycle →
  Container → Context), sonra demo (Selam Duvarı), sonra kanıt (testler, benchmark).

---

## Hedef kavram haritası

| Özellik | Kavram | Dosya |
|---|---|---|
| `/hello` | Route, handler | `routes/web.rs`, `http/handlers/greetings.rs` |
| `/hello/{name}` | `Params<T>` | `greetings.rs` |
| `/hello/{lang}/{name}` | Enum ile type validation → 404 | `greetings.rs` |
| `Greeter` sayacı | Container, singleton, `AtomicU64` | `services/greeter.rs`, `app.rs` |
| `detect_locale` | Middleware, Context, log | `http/middleware/`, `app.rs` |
| `/` link listesi | `route!` ile compile-time güvenli link | `greetings.rs` |
| `/api/stats` | `api` group, `Json<T>` | `routes/api.rs` |
| `booted` + `/up` | Lifecycle, fail-fast | `app.rs` |
| `WallMessage` | Model, migration, enum kolon | `models/`, `database/migrations/` |
| `/wall` sayfası | Inertia, `props!`, React | `resources/js/pages/Wall/Index.tsx` |
| Selam formu | `Valid<T>`, validation, CSRF, flash | handler + `Index.tsx` |
| "N selam var" rozeti | Shared prop, `#[laravel::once]` | `HandleInertiaRequests`, `models/` |
| Testler | Test, service swap | `tests/` |
| Benchmark | Neden hızlı: tek boot, singleton, Tokio task | `README.md` |
