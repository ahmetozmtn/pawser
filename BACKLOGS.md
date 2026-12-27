# Pawser iş listesi

## Güncel ilerleme (Current Progress)

| Alan | Durum |
|---|---|
| Aktif aşama | M2 — Yerel X11 ve etkileşimler (dal: `dev`) |
| Mevcut görev | Aktif görev yok. (PW-008 canlı yerel KDE X11 / GNOME X11 doğrulaması eksik ortam nedeniyle `Sürüyor`.) |
| Son tamamlanan | PW-009 — Pati, tutunma, yuvarlanma ve şaşırma klipleri ile çekirdek etkileşim kuralları. |
| Sonraki görev | PW-010 (XI2 düğme ve kaydırma bağlantısı) veya PW-011 (isteğe bağlı KWin C++ eklentisi). Başlamak için kullanıcı onayı bekleniyor. |
| Engeller | Bu CachyOS ortamında `kwin_x11`, `gnome-shell` ve `Xvfb`/`Xephyr` kurulu değil (PW-008 ve PW-010 canlı X11 doğrulamalarını etkiler). |
| Son güncelleme | 2026-12-27 |

## İş listesinin kullanımı

M1–M5 teslim sırasını gösterir. **P0** ilgili aşamanın temel işlerini, **P1** ek deneyimi belirtir. Tablo içindeki önkoşullar işlerin teknik bağımlılıklarıdır. Durum için Bekliyor, Sürüyor, Engelli veya Bitti kullan. Biten işin kanıtını aynı dosyanın sonuna ekle.

Her satır [ürün gereksinimlerine](PRD.md) ve [test planına](docs/TESTING.md) bağlıdır. İlk [KWin deneyi](docs/fizibilite.md) araştırma kanıtıdır. Aşağıdaki ürün testleri çalışan Pawser üzerinde tekrarlanacak.

## M1 — KDE Wayland üzerinde çalışan Mochi

Hedef, fiziksel çift ekranda takip, uyku ve güvenli duraklatma. Temel takip için C++ eklentisi veya ayarlar penceresi gerekmemeli.

| İş | Öncelik | Önkoşul | Teslim ve kabul ölçütü | İzleme | Durum |
|---|---|---|---|---|---|
| PW-019 | P0 | — | Çevrimdışı dil altyapısı. Rust mesajları ve React dil seçicisi Türkçe, İngilizce, sistem dili ve eksik çeviri durumlarını destekler. | PR-10 · T12 | Bitti |
| PW-001 | P0 | — | Mevcut Cargo çalışma alanına taşınabilir davranış çekirdeğini ekle. Sahte saat ve sentetik olaylarla ilk test grafik oturumu olmadan geçer. Çalıştırma komutları README'ye eklenir. | PR-03 · T01 | Bitti |
| PW-002 | P0 | — | Mochi'nin ilk saydam kareleri ve klip tanımı. M1 pozları üç boyutta tanınır, bozuk kare bildirimi anlaşılır. | PR-03 · T02 | Bitti |
| PW-003 | P0 | PW-001, PW-002 | Hareket motoru ve yerel çizim denemesi. Yürüme, koşma, uyku ve uyanma aynı olay dizisinde tekrarlanır. | PR-03 · T01, T02 | Bitti |
| PW-004 | P0 | PW-001 | Oturum keşfi, arka plan süreci ve KWin konum bağlantısı. XWayland yanlış seçilmez, bağlantı kaybı ile hareketsizlik ayrılır. | PR-01, PR-08 · T03, T08 | Bitti |
| PW-005 | P0 | PW-003, PW-004 | KDE Wayland yüzeyi. Mochi yerel uygulamalar üzerinde görünür, odak ve fare olayları alttaki uygulamada kalır. | PR-02 · T04 | Bitti |
| PW-006 | P0 | PW-005 | Çıkış başına ölçek ve yerleşim. Monitör geçişi, ekran çıkarma ve kenarda yön değiştirme iz bırakmaz. | PR-04 · T05 | Bitti |
| PW-007 | P0 | PW-005 | Komut satırından durum, duraklatma, devam ve çıkış. Kilit açılması kullanıcı kararını korur. İlk CPU ve bellek ölçümleri kaydedilir. | PR-05, PR-08 · T06, T08, T10 | Bitti |

## M2 — Yerel X11 ve etkileşimler

| İş | Öncelik | Önkoşul | Teslim ve kabul ölçütü | İzleme | Durum |
|---|---|---|---|---|---|
| PW-008 | P0 | PW-003, PW-004 | Ortak X11 adaptörü. Yerel KDE X11 ve GNOME X11 ayrı ayrı sınanır. Saydamlık veya giriş güvenliği yoksa yüzey kapanır. | PR-01, PR-02, PR-04 · T03, T04, T05 | Sürüyor |
| PW-009 | P1 | PW-003 | Pati, tutunma, yuvarlanma ve şaşırma klipleri. Sentetik olaylarda kısa basış ve sürükleme ayrılır. Kaynak kaybı tutunmayı bitirir. | PR-06 · T01, T02, T07 | Bitti |
| PW-010 | P1 | PW-008, PW-009 | XI2 düğme ve kaydırma bağlantısı. Fiziksel tekerlek ve touchpad denemelerinde aynı olay çift tepki üretmez. | PR-02, PR-06 · T04, T07 | Bekliyor |
| PW-011 | P1 | PW-005, PW-009 | İsteğe bağlı KWin C++ eklentisi. Uyumlu sürümde düğme ve eksen olayları çalışır, uyumsuz veya eksik eklentide betikle takip sürer. | PR-06, PR-09 · T03, T07, T11 | Bekliyor |

## M3 — GNOME Wayland

| İş | Öncelik | Önkoşul | Teslim ve kabul ölçütü | İzleme | Durum |
|---|---|---|---|---|---|
| PW-012 | P0 | PW-003, PW-004, PW-007 | GJS konum kaynağı ve Clutter çizimi. En az iki hedef Shell sürümünde takip, eklentiyi kapatma, kilit ve geri dönüş sınanır. İletişim gecikmesi kaydedilir. | PR-01, PR-02, PR-04, PR-05 · T03, T04, T05, T06, T10 | Bekliyor |
| PW-013 | P1 | PW-009, PW-012 | GNOME üzerinde düğme ve kaydırmayı ayrı doğrula. Güvenilir olmayan tepki kapalı kalır, durum sorgusu nedenini bildirir. | PR-02, PR-06, PR-09 · T04, T07, T11 | Bekliyor |

## M4 — Kullanıcı deneyimi ve karakterler

| İş | Öncelik | Önkoşul | Teslim ve kabul ölçütü | İzleme | Durum |
|---|---|---|---|---|---|
| PW-014 | P0 | PW-007, PW-019 | Ayarlar ve kalıcı tercihler. Kullanıcı boyutu ve dili değiştirir, hareketi azaltır, duraklatır ve yetenekleri görür. Dil tercihi Rust ile eşitlenir ve yeniden açılışta korunur. Pencere kapanınca arka plan takibi sürer. | PR-05, PR-07, PR-09, PR-10 · T06, T09, T12 | Bekliyor |
| PW-015 | P1 | PW-009, PW-014 | Luna, Biscuit ve Mallow için paketler. Karakter seçimi kalıcıdır. Geçersiz paket güvenli biçimde reddedilir ve Mochi kullanılabilir kalır. | PR-03, PR-07 · T02, T09 | Bekliyor |
| PW-016 | P1 | PW-014 | Yerel ses ve sessiz mod. Ses ilk açılışta kapalıdır. Aygıt çıkarma, kilit veya duraklatma sonrasında istenmeyen ses çalmaz. | PR-05, PR-07 · T06, T09 | Bekliyor |

## M5 — Linux yayın adayı

| İş | Öncelik | Önkoşul | Teslim ve kabul ölçütü | İzleme | Durum |
|---|---|---|---|---|---|
| PW-017 | P0 | PW-006, PW-008, PW-012, PW-014 | Hedef paketleri ve sürümleri seç. Temiz kurulum, yükseltme, eksik eklenti, kaldırma ve yeniden kurulum sonuçlarını kaydet. | PR-01, PR-09 · T03, T11 | Bekliyor |
| PW-018 | P0 | PW-017 | Yayın matrisini doldur. Temel testleri, gizlilik ve performans sonuçlarını, açık sorunları ve destek listesini yayımla. Sürümün kaynak kodunu, açık kaynak lisansını, derleme adımlarını ve paket, görsel ve seslerin kullanım koşullarını doğrula. | PR-01–PR-10 · T01–T12 | Bekliyor |

P1 işleri teslim edilmediyse ilgili işlevi yayın kapsamından ve kullanıcıya sunulan seçeneklerden çıkar. PW-018 sırasında desteklenen her isteğe bağlı özellik için aynı paketteki test sonucunu kontrol et. Sınanmayan bir oturumu başarılı sayma.

## Tamamlanma kayıtları

- **PW-019 · 2026-12-27** — [Dil altyapısı](locales/README.md). Linux üzerinde Rust 1.99.1 ile üç test, Node.js 26.12.1 ve jsdom ile dokuz test geçti. Rust biçim ve Clippy kontrolleri ile TypeScript tür kontrolü geçti. T12'nin bileşen adımları doğrulandı. Masaüstünde kalıcılık ve süreçler arası eşitleme PW-014 kapsamında.
- **PW-001 · 2026-12-27** — [Taşınabilir davranış çekirdeği](crates/pawser-core/src/lib.rs). Linux üzerinde Rust 1.99.1 ile grafik oturumu olmadan 13 çekirdek testi ve 3 dil testi geçti. Biçim ve Clippy kontrolleri geçti. T01 kapsamında [sentetik olay testleri](crates/pawser-core/tests/replay.rs) hareket eşiklerini, uyku ve uyanma geçişlerini ve konum kaynağının kaybını doğruladı. Animasyon kareleri ve masaüstünde çizim bu adımda sınanmadı.
- **PW-002 · 2026-12-27** — [Mochi paketi](assets/pets/mochi/README.md). T02 için iki yönde 62 PNG, 32/48/64 pikselde açık, koyu ve desenli zeminlerde incelendi. Pozlar ayırt edildi, kenarda hale veya döngü sınırında belirgin sıçrama görülmedi. WebP önizlemelerinde beş döngü iki tur, uyanma bir kez kare kare kontrol edildi. Geçici kopyadaki eksik ve bozuk koşu karesi Türkçe ve İngilizce dosya adıyla bildirildi. Linux üzerinde 19 Rust ve 9 React testi, biçim, Clippy ve TypeScript kontrolleri geçti. Masaüstü çizimi ve fiziksel ekran ölçeklemesi sınanmadı.
- **PW-003 · 2026-12-27** — [Hareket ve çizim testleri](crates/pawser-renderer/tests/replay.rs). T01 ve T02'nin M1 kapsamındaki sentetik olay dizisinde iki oynatmanın pozları, kareleri ve pikselleri 32, 48 ve 64 pikselde eşleşti. Kaynak kesilince katman temizlendi. Linux'ta grafik oturumu olmadan [tiny-skia denemesi](crates/pawser-renderer/examples/replay.rs) iki kez aynı 224 karelik, 8 saniyelik APNG dosyasını üretti. İlk ve son kare eşleşti. 22 Rust testi, biçim ve Clippy kontrolleri geçti. Gerçek işaretçi, masaüstü yüzeyi ve ekran kenarları sınanmadı.
- **PW-004 · 2026-12-27** — [İzole KWin testi](tools/test-kwin.sh). KWin 6.8.1 sanal çıkışında doğrudan ve başlatıcıyla bağlantı, geçersiz soket, ikinci süreç, hareketsizlik, betik kaybı ve temiz kapanış denendi. T03 için X11, GNOME, destek dışı masaüstü ve çelişkili oturum ipuçları sentetik değişkenlerle sınandı. T08 için dış ağ olmadan normal kullanıcıyla ayrı bir sanal oturumda başlangıç konumu ve üç sentetik hareket doğrudan süreç adresine ulaştı. Süreç çıktısında koordinat görülmedi. 23 Rust ve 9 React testi, biçim, Clippy ve TypeScript kontrolleri geçti. Fiziksel masaüstü, kilit ekranı, gerçek X11 ve GNOME oturumları sınanmadı.
- **PW-005 · 2026-12-27** — KWin 6.8.1, tek sanal 800 × 600 çıkış, Qt 6.12.0 Wayland uygulaması. T04 için aynı pencerede Pawser kapalı ve açıkken 100'er sentetik tıklama, her iki durumda 100 basma ve 100 bırakma üretti. Metin seçimi, dosya bırakma hedefi, kaydırma miktarı ve metin alanının klavye odağı aynı kaldı. Ekran görüntülerinde Mochi uygulama üzerinde konum değiştirdi. Tıklamalar boyunca karakter sabit tutulduğunda da sonuç değişmedi. [İzole test](tools/test-kwin.sh) doğrudan ve başlatıcı üzerinden boş giriş bölgesini, kapalı klavye etkileşimini ve kare gönderimini doğruladı. 24 Rust ve 9 React testi, biçim, Clippy ve TypeScript kontrolleri geçti. Fiziksel ekran, çoklu çıkış ve kilit sınanmadı.
- **PW-006 · 2026-12-27** — T05 için KWin 6.8.1 üzerinde 800 × 600 çözünürlüklü iki sanal çıkış, %100 ve %150 ölçek, 120 mantıksal piksel düşey fark kullanıldı. Sentetik geçişler, köşeler, çıkışın devre dışı bırakılıp yeniden etkinleştirilmesi ve canlı ölçek değişimi sınandı. Ekran görüntülerinde tek karakter görüldü. Beş gidiş gelişte protokol kaydında yüzeyler çakışmadı. [Yerleşim testleri](crates/pawser-animation/src/placement.rs) negatif koordinatları, ekran boşluklarını ve kenarları doğruladı. 26 Rust testi, biçim, Clippy ve üç [sanal KWin denemesi](tools/test-kwin.sh) geçti. Fiziksel ekran ve kablo çıkarma sınanmadı.
- **PW-007 · 2026-12-27** — [Denetim](crates/pawser-daemon/src/control.rs) ve [ekran kilidi](crates/pawser-daemon/src/lock.rs) modülleri ile [ilk performans ölçümleri](docs/PERFORMANCE.md). T06 için üç [izole KWin 6.8.1 denemesi](tools/test-kwin.sh) (tek çıkış, başlatıcı ve çoklu çıkış) `status`, `pause`, `resume` ve `quit` komutlarını, kilit açılışında elle duraklatmanın korunmasını, kilit servisi kaybolduğunda güvenli kapanışı ve temiz betik/yüzey kaldırımını doğruladı; ayrı sanal oturumda KWin'in kendi `org.freedesktop.ScreenSaver` kilit sinyali sınandı. T08 için dış ağ olmadan normal kullanıcıyla tüm denetim komutları doğrulandı. T10 için üç tekrarlı sanal KWin ölçümünde `pawser-daemon` boşta %0,17, hareketli %2,70 medyan CPU ve 5,78 MiB tepe PSS verdi; 60 Hz harekette KWin ek CPU maliyeti +%3,43 medyan olarak işaretlendi ve yazılım zaman damgalı gönderim gecikmesi p50 0,51 ms / p95 4,01 ms ölçüldü. 29 Rust ve 9 React testi, biçim, Clippy ve TypeScript kontrolleri geçti. Fiziksel ekran yenilemesi, uçtan uca görünür gecikme, gerçek askıdan dönüş ve fiziksel çift monitör sınanmadı.
- **PW-008 (kısmi · Sürüyor) · 2026-12-27** — [Ortak X11 adaptörü](crates/pawser-daemon/src/x11.rs) ve GNOME/KDE [kilit izleyicisi](crates/pawser-daemon/src/lock.rs) `feat/m2-x11-interactions` dalında uygulandı. 32 bit ARGB görsel seçimi, XShape >= 1.1 doğrulaması, `Xft.dpi` ölçekleme, çoklu monitör/negatif koordinat/tek sayılı genişlik yerleşimi ve premultiplied ARGB32 paketleme birim testleri geçti (toplam 36 Rust ve 9 React testi, `fmt`, `clippy -D warnings`, TypeScript). [İzole XWayland koruma betiği](tools/test-x11-guard.sh) X11 kipinde XWayland'ın hem KDE hem GNOME için EN/TR mesajlarla reddedildiğini ve [izole KWin testi](tools/test-kwin.sh) KDE Wayland gerilemesi olmadığını doğruladı. Kalan eksikler: bu makinede `kwin_x11`, `gnome-shell` ve `Xvfb`/`Xephyr` kurulu olmadığı için yerel KDE X11 ve GNOME X11 oturumlarında canlı T03, T04 ve T05 testleri henüz yapılamadı.
- **PW-009 · 2026-12-27** — [Mochi paketi](assets/pets/mochi/README.md) (`swat`, `hold`, `roll`, `dizzy` — toplam 10 klip, 106 saydam PNG), [çekirdek etkileşim durumları](crates/pawser-core/src/lib.rs) ve [animasyon/çizim tekrar oynatma testleri](crates/pawser-renderer/tests/replay.rs). T01 ve T07 için sentetik olaylarda kısa basış (`Swatting`) ile sürükleme (`Holding`) eşik sınırında ayrıldı; kaynak kaybı (`SourceLost`) ve düğme kaynağı kaybı (`ButtonSourceLost`) tutunmayı temiz sonlandırdı; kaydırma ve hızlı yön değişimi tek tepki üretti; bağımsız yetenek kapatma ve azaltılmış hareket doğrulandı. T02 için tüm 106 karenin 128 × 128 saydam kenar boşluğu ve [64, 118] ortak zemin noktası doğrulandı; 32/48/64 piksel açık, koyu ve desenli zemin önizlemeleri incelendi; eksik M2 karesi (`swat-1-right.png`) dosya adıyla bildirildi. 41 Rust testi, biçim, Clippy ve `check_pet` geçti. Gerçek fiziksel düğme ve tekerlek olaylarının X11/KWin bağlantısı PW-010 ve PW-011 kapsamındadır.
