# Pawser test ve yayın planı

Bir oturumu desteklenenler listesine eklemek için o oturumda çalışan ürünün sonucunu kaydet. [Fizibilite deneyi](fizibilite.md) KWin giriş yolunu araştırdı. [Dil bileşenlerinin testleri](../BACKLOGS.md) masaüstü desteğini doğrulamaz.

## Ortam matrisi

Her yeni sürüm veya paket için yeni kayıt aç. Aynı adaptörü kullansalar da iki masaüstünün sonucunu ayrı tut.

| Masaüstü | Oturum | Temel takip | Düğme | Kaydırma | Kanıt |
|---|---|---|---|---|---|
| KDE Plasma | Wayland | Sınanmadı | Sınanmadı | Sınanmadı | — |
| KDE Plasma | Yerel X11 | Sınanmadı | Sınanmadı | Sınanmadı | — |
| GNOME | Wayland | Sınanmadı | Sınanmadı | Sınanmadı | — |
| GNOME | Yerel X11 | Sınanmadı | Sınanmadı | Sınanmadı | — |

Sonuçlar **Geçti**, **Kaldı**, **Sınanmadı** veya **Uygulanamaz** olabilir. Uygulanamaz için gerekçe yaz. XWayland denemesi yerel X11 satırını kapatmaz. Sanal ekran, VM ve fiziksel cihaz kanıtlarını ayır.

Geliştirme sırasında yalnızca işin kabul ölçütüne karşılık gelen test adımlarını çalıştırabilirsin. Örneğin PW-001 için T01'in sahte saat ve tekrar oynatma adımlarını kaydet. Henüz uygulanmayan tepki adımlarını sınanmadı olarak bırak. Yayın değerlendirmesinde her etkin özellik için ilgili senaryonun tamamını çalıştır.

## Testler

| Kimlik | Uygulama | Geçme koşulu | Gereksinim |
|---|---|---|---|
| T01 | Sahte saatle yavaş hareket, hızlanma, bekleme, uyanma, kısa basış ve basılı hareket dizilerini iki kez oynat. Eşiklerin iki yanını dene. | Aynı anda aynı poz ve kare seçilir. Kaynak kesintisinde eski durum aktarılmaz. | PR-03, PR-06 |
| T02 | Her klibi [tasarım rehberindeki](DESIGN.md) üç boyutta ve üç zemin türünde oynat. Eksik bir kareyle tekrar yükle. | Siluet okunur, tepkiler birbirinden ayırt edilir, döngüde sıçrama ve kenarda hale yoktur. Bozuk içerik kontrollü biçimde reddedilir. | PR-03, PR-06, PR-07 |
| T03 | Oturum keşfini yerel X11, Wayland ve XWayland birlikteyken, eklenti eksikken ve desteklenmeyen bir masaüstü örneğinde dene. | Doğru adaptör veya açıklamalı pasif durum seçilir. Eski konumda görünür karakter kalmaz. | PR-01, PR-09 |
| T04 | Aynı test penceresinde Pawser kapalı ve açıkken 100 tıklama yap. Karakterin üzerinden metin seç, dosya sürükle ve kaydır. Klavye odağını karşılaştır. | Kayıp ve çift tıklama sıfır. Seçim, bırakma hedefi, kaydırma yönü ve odak aynı. | PR-02 |
| T05 | %100 ve %150 ölçekli, düşey ofsetli iki çıkış arasında geç. Negatif koordinat, kenar, ekran çıkarma ve geri takmayı dene. | Tek karakter görünür. Görsel boyut tutarlı, tıklama noktası açık ve önceki alan temizdir. | PR-04 |
| T06 | İzlerken ve duraklatılmışken ayrı ayrı kilitle, aç ve askıdan dön. Eklentiyi kapat, süreci sonlandır ve yeniden başlat. | Kilitte çizim ve ses yoktur. Duraklatma korunur. Çıkışta artık yüzey, girdi aboneliği veya takılı düğme kalmaz. | PR-05 |
| T07 | Pati, sürükleme, kaydırma ve sallamayı tek tek dene. Düğme ve eksen kaynaklarını ayrı kapat. Basılıyken bağlantıyı kes. | Bir olay tek tepki üretir. Eksik yetenek yalnızca bağlı tepkileri kapatır. Tutunma sonlanır. | PR-06 |
| T08 | Ağ kapalı, normal kullanıcıyla başlat. İzinleri, yazılan dosyaları, günlükleri ve oturum veri akışını incele. | Temel takip çalışır. Klavye içeriği, kalıcı gerçek hareket izi, genel koordinat yayını veya telemetri yoktur. | PR-08 |
| T09 | Ayarları değiştir, pencereyi kapat, uygulamayı yeniden başlat. Bozuk ayar, eksik karakter, eksik eklenti, kapalı ses aygıtı ve azaltılmış hareketi dene. | Tercihler korunur. Sorunlu ayarlar güvenli değerlerle açılır. Eksik eklentinin etkisi görünür. Sessiz modda ses duyulmaz. Azaltılmış harekette sallama ve yuvarlanma oynatılmaz. | PR-07, PR-09 |
| T10 | Aşağıdaki yöntemle boşta, hareketli ve ayarlar kapalıyken ölç. | Sonuçlar ortam ve ölçüm yöntemiyle raporlanır. Hedef aşımları ayrıca işaretlenir. | PR-03, PR-05 |
| T11 | Temiz kurulum, sürüm yükseltme, uyumsuz eklenti, kaldırma ve yeniden kurulum uygula. | Bozuk eklenti masaüstünü engellemez. Durum doğru gösterilir. Kaldırınca Pawser otomatik başlamaz. | PR-09 |
| T12 | Bileşenlerde Türkçe sistem dili, elle seçim, eksik metin, desteklenmeyen dil ve yazı yönünü dene. Masaüstünde seçimi değiştir, yeniden başlat ve sistem diline dön. | Bileşenler Türkçe ve İngilizce arasında geçer. Eksik metin İngilizce görünür. Belge yönü dile uyar. Masaüstünde tercih korunur ve yerel mesajlarla arayüz aynı dili kullanır. | PR-10 |

## Performans ölçümü

1. Donanımı, güç profilini, çözünürlüğü, ölçeği, yenileme hızını ve sürüm derlemesini kaydet. Aynı masaüstünü Pawser kapalıyken de ölç.
2. Ayarları kapat. 30 saniye ısınmadan sonra 60 saniye hareketsiz, ardından 60 saniye aynı sentetik hareket dizisiyle ölç. Üç tekrarda medyanı ve en kötü sonucu ver.
3. CPU'yu bir mantıksal çekirdek %100 olacak şekilde ifade et. Arka plan süreçlerinin toplam PSS değerini ve eklenti yüklendiğinde Shell veya KWin'deki ek maliyeti ayrı yaz. Masaüstü sürecinin tamamını Pawser'a yükleme.
4. Hareketli bölümde sunulan kareleri ve gecikmenin p50/p95 değerlerini raporla. İlk görünür tepki için fiziksel girdi ile ekran değişimini birlikte ölç. Yalnızca yazılım zaman damgaları varsa sonucu olaydan çizim gönderimine kadar ölçülen süre diye etiketle. Bu ölçüm ekranda görülme süresini kanıtlamaz.
5. [PRD hedefleriyle](../PRD.md) karşılaştır. Gecikme değerlendirmesinde panelin yenileme aralığını belirt. Ölçülemeyen metrikleri açık bırak.

## Yayın kararı

Girdi kaybı, odak çalma, kilit ekranında veri işleme, kalıcı hareket kaydı veya masaüstü kararsızlığı ilgili yapılandırmanın yayınını engeller. Ek bir tepki güvenilir çalışmıyorsa o tepkiyi devre dışı bırakıp temel takibi yeniden sına. Destek listesine yalnızca doğrulanan sürüm ve özellikleri geçir.

### Kayıt şablonu

| Alan | Doldurulacak bilgi |
|---|---|
| Kimlik | Tarih, sürüm veya commit, paket, [iş kimliği](../BACKLOGS.md), test kimlikleri |
| Ortam | Dağıtım, masaüstü ve compositor sürümü, oturum, eklenti sürümü, donanım veya VM |
| Ekran ve girdi | Ekran düzeni, ölçek ve Hz, fare veya touchpad |
| Sonuç | Beklenen, gerçekleşen, durum, açık sorun ve tekrar adımları |
| Kanıt | Ölçüm özeti ve kişisel veri içermeyen test çıktısı |
