# Pawser ürün gereksinimleri

**Durum** — İlk Linux sürümü için çalışma belgesi · 27 Aralık 2026

Pawser'ın amacı, imleci sık kullanan kişilere çalışmalarını bölmeden eşlik eden, küçük ve canlı bir masaüstü karakteri sunmak. Başarı için en önemli koşul, kullanıcının Pawser açıkken de aynı hassasiyetle yazı seçebilmesi, tıklayabilmesi ve sürükleyebilmesi.

## Kullanıcı deneyimi

1. Kullanıcı Pawser'ı açar. Uygulama etkin masaüstünü, oturum türünü ve kullanılabilir işlevleri belirler. Gerekli eklenti eksikse hangi bileşenin eksik olduğunu açıklar.
2. İlk geçerli konum geldiğinde Mochi işaretçinin yanında görünür. Hareket hızına göre yürür veya koşar. İşaretçi durunca sakinleşir ve bir süre sonra uyur.
3. Kullanıcı bir bağlantıya tıklar. Desteklenen oturumda Mochi pati atarken bağlantı ilk tıklamada açılır. Desteklenmeyen tepki için kullanıcıdan ek sistem ayrıcalığı istenmez.
4. Kullanıcı sunum öncesi Pawser'ı duraklatır. Karakter ve ses kaybolur. Ayarları tekrar açıp devam ettirebilir veya uygulamadan tamamen çıkabilir.

## Kapsam ve sürüm sınırları

| Hedef | Teslim edilecek deneyim |
|---|---|
| İlk çalışan sürüm, M1 | KDE Wayland üzerinde tek Mochi, takip, dinlenme, uyku, uyanma, iki ekran, duraklatma ve çıkış. Kontrol için komut satırı yeterli. |
| Linux kapsamı, M2–M4 | KDE X11, GNOME X11 ve GNOME Wayland yolları. Uygun ortamlarda ek tepkiler, karakter ve boyut seçimi, isteğe bağlı ses ve kalıcı ayarlar. |
| Yayın, M5 | Kurulumu, yükseltmesi ve kaldırması denenmiş paketler ile test edilen ortam ve özelliklerin açık listesi. |

Her oturum bir **hedef**. GNOME veya KDE'nin belirli bir sürümünde yerel X11 oturumu sunulmuyorsa o sürüm için X11 desteği ilan edilmez. Sanal makineler ayrı bir ürün hedefi oluşturmuyor.

**Şimdilik kapsam dışında** — Sistem imlecini değiştirme veya gizleme, ekran kaydından otomatik dışlama, diğer Linux masaüstleri, Windows ve macOS uygulamaları, web playground, üçüncü taraf karakter mağazası ve bulut hesabı.

## İşlevsel gereksinimler

Kimlikler iş listesinde ve testlerde sabit kalır. Temel gereksinimler desteklenen tüm oturumlar için geçerlidir. Koşullu işlevler yalnızca ilgili yetenek doğrulanınca açılır.

| Kimlik | Gereksinim | Kabul ölçütü |
|---|---|---|
| PR-01 | Oturum ve yetenekler | Yerel X11 ile Wayland ayrılır. Desteklenmeyen oturumda veya eksik bağlantıda karakter görünmez ve neden kullanıcıya bildirilir. |
| PR-02 | Girdi ve odak | Sistem imleci ve gerçek tıklama noktası korunur. Karakterin üzerinde tıklama, metin seçimi, sürükleme ve kaydırma alttaki uygulamaya ulaşır. Klavye odağı değişmez. |
| PR-03 | Takip | İlk karakter Mochi'dir. Yavaş ve hızlı hareketlerde yürüyüş ve koşu ayırt edilir. Durduğunda dinlenir, sonra uyur. İlk yeni harekette uyanır. |
| PR-04 | Ekran düzeni | Farklı ölçekli ekranlar, kenarlar ve ekran çıkarma desteklenir. Takip sırasında tek karakter görünür, eski ekranda iz kalmaz. |
| PR-05 | Yaşam döngüsü | Duraklatma ve kilit sırasında görüntü, ses ve olay işleme durur. Kilit açılması kullanıcının duraklatma seçimini bozmaz. Çıkışta yüzeyler ve bağlantılar kaldırılır. |
| PR-06 | Koşullu tepkiler | Kısa basışta pati, basılı hareketle tutunma, kaydırmada yuvarlanma, hızlı yön değişiminde şaşırma. Veri kaybı tutunmayı bitirir. Aynı hareket iki kez oynatılmaz. |
| PR-07 | Kişiselleştirme | Kullanıcı karakteri ve boyutu seçer, hareket yoğunluğunu azaltabilir ve sesi kapatabilir. Varsayılan ses kapalıdır. Seçimler yeniden başlatmada korunur. |
| PR-08 | Yerel ve özel kullanım | Hesap, ağ bağlantısı, root, klavye kaydı veya sürekli ekran paylaşımı gerekmez. Gerçek işaretçi hareketleri kaydedilmez. |
| PR-09 | Kurulum ve kurtarma | Eksik veya uyumsuz eklenti açıkça belirtilir. Konum ve çizim hâlâ çalışıyorsa temel takip sürer. Kaldırma sonrasında masaüstünde etkin Pawser bileşeni kalmaz. |
| PR-10 | Dil seçimi | İlk sürüm Türkçe ve İngilizce sunar. İlk açılışta sistem dili izlenir. Desteklenmeyen dil veya eksik çeviride İngilizce kullanılır. Kullanıcı ayarlarda dili anında değiştirebilir ve sistem diline dönebilir. Tercih sonraki açılışta korunur. |

## Destek seviyeleri

| Kullanılabilir yetenekler | Kullanıcının gördüğü sonuç |
|---|---|
| Konum ve giriş almayan çizim | Temel takip, yürüyüş, koşu, uyku ve uyanma |
| Temel takip ve düğme olayları | Pati ve tutunma da etkin |
| Temel takip ve kaydırma | Yuvarlanma da etkin |
| Konum veya güvenli çizim eksik | Masaüstü karakteri kapalı. Durum ve varsa düzeltme adımı kontrol arayüzünde görünür. |

Sallama tepkisi konum geçmişinden hesaplanır. Azaltılmış hareket açıkken sallama ve yuvarlanma kapatılır. Bir yetenek kaybı diğer bağımsız tepkileri kapatmaz.

## Kalite hedefleri

- **Girdi doğruluğu.** Kontrollü denemelerde Pawser kaynaklı kayıp veya çift tıklama, odak çalma ve takılı kalan sürükleme sayısı sıfır olmalı.
- **Görsel kalite.** Mochi 32, 48 ve 64 mantıksal pikselde açık ve koyu zemin üzerinde tanınmalı. Ayrıntılar için [tasarım rehberi](docs/DESIGN.md).
- **Kaynak kullanımı.** İlk ölçüm hedefleri boşta tek çekirdeğin %0,5'inden, harekette %3'ünden az CPU ve ayarlar kapalıyken 50 MB'tan az arka plan belleği. Hareketli sahnede 60 FPS ve ilk görünür tepki için 16 ms altı hedeflenir. Bunlar ölçülmüş sonuçlar değildir. Donanım ve yöntem [test planında](docs/TESTING.md) kayıt altına alınır.

## Açık kaynak dağıtımı

Pawser açık kaynak olarak yayımlanacak. Her sürümün kaynak kodu, lisans metni ve kaynak koddan derleme adımları birlikte erişilebilir olacak. Karakter görsellerinin ve seslerin kaynağı ile kullanım koşulları ayrıca belgelenecek.

## Henüz kararlaştırılmayanlar

Hangi açık kaynak lisansının kullanılacağı, görsel ve seslerin paylaşım koşulları, minimum Plasma ve GNOME Shell sürümleri ile ilk dağıtım paketleri henüz belirlenmedi. Paket kararı kurulum denemelerine, destek listesi gerçek oturum testlerine dayanacak.
