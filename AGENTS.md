@RTK.md

# Pawser çalışma yönergeleri

Bu dosya proje kökü ve alt dizinleri için geçerlidir. Proje belgelerini ve kullanıcıya dönük açıklamaları Türkçe yaz. Kod, tür ve API adlarında mevcut teknik adlandırmayı koru.

## Git ve GitHub dili

[Katkı rehberini](CONTRIBUTING.md) izle. Dal adlarını, commit mesajlarının tamamını, PR ve issue başlıklarını, açıklamalarını, yorumlarını ve kod incelemelerini İngilizce yaz. Commit ve PR başlıklarında Conventional Commits biçimini kullan. Push öncesinde dal adını ve gönderilecek commit mesajlarını kontrol et. Squash ve merge mesajlarında da İngilizce kullan.

## Başlarken

1. [README](README.md) ile mevcut aşamayı, [PRD](PRD.md) ile kapsamı, [BACKLOGS](BACKLOGS.md) ile ilgili işi ve önkoşullarını kontrol et. Açık kullanıcı talebi iş sırasından önce gelir.
2. Mimari değişiklikte [karar kayıtlarını](ADR.md) ve [bileşen sınırlarını](docs/ARCHITECTURE.md) oku. Öneri durumundaki teknolojileri kurulu bağımlılık sayma.
3. Çalışma ağacını incele. Kullanıcının ilgisiz değişikliklerini koru. [RTK yönergesini](RTK.md) izle.

## Uygulama sınırları

- Linux hedefleri KDE Plasma ve GNOME'un yerel X11 ve Wayland oturumlarıdır. Diğer masaüstleri, Windows ve macOS için açık bir kapsam değişikliği olmadan uygulama kodu ekleme.
- Ortak motorun zamanını ve olaylarını dışarıdan ver. X11, Wayland, D-Bus, KWin, GJS ve pencere türlerini platform katmanında tut. Yeni davranışı her adaptörde ayrı yazma.
- Sistem imlecini görünür bırak. Giriş almayan yüzey doğrulanamıyorsa çizimi durdur. Olayları yakalayıp yeniden gönderme. Wayland'da XWayland kök konumuna güvenme.
- KWin ve GNOME Shell olay işleyicilerinde bekleyen IPC, dosya okuma veya ağır çizim yapma. Eklenti kapandığında zamanlayıcıları, sinyalleri ve aktörleri temizle.
- Gerçek fare koordinatlarını ve tuşları günlüklere, test verilerine veya kalıcı depoya yazma. Testlerde sentetik olay kullan. Temel takip için root, geniş aygıt erişimi veya ekran kaydı isteme.
- Eklenti geliştirmesinde izole oturumları tercih et. Kullanıcının etkin masaüstü ayarlarını veya eklentilerini bir testin yan etkisi olarak değiştirme.
- Görsel değişikliklerde [karakter rehberini](docs/DESIGN.md) izle. Onaylı konsept görselini koru. Kaynak ve kullanım koşulları belirsiz üçüncü taraf görselleri dağıtma.
- Uygulamanın kullanıcıya gösterdiği metinleri [çeviri rehberine](locales/README.md) göre İngilizce ve Türkçe kaynaklara ekle. Sistem dili seçimini koru. Dil desteği Git ve GitHub'ın İngilizce yazım kuralını değiştirmez.

## Doğrulama ve teslim

Belge değişikliklerinde göreli bağlantıları, görsel yollarını, gereksinim kimliklerini ve iş bağımlılıklarını denetle. Kod eklendikçe çalıştığı doğrulanan komutları README'ye kaydet.

Rust değişikliklerinde kök dizinde aşağıdaki kontrolleri çalıştır. Ayarlar veya çeviriler değiştiğinde [README](README.md) içindeki npm kontrollerini de çalıştır. Grafik oturumu gerektiren testlerin ortamını ayrıca belirt.

```sh
rtk proxy cargo fmt --all -- --check
rtk proxy cargo clippy --workspace --all-targets -- -D warnings
rtk proxy cargo test --workspace
```

- Değişiklikle ilgili [testleri](docs/TESTING.md) uygula. Ortam eksikse sınanamayan kombinasyonu açıkça bildir. İzole bir denemeyi fiziksel cihaz veya başka masaüstü sonucu olarak kaydetme.
- Davranış değiştiğinde PRD ve kabul ölçütlerini eşleştir. Kabul edilmiş bir mimari kararı değiştirirken önceki gerekçeyi koruyan yeni ADR ekle.
- Bir işi ancak kabul ölçütü karşılandığında Bitti olarak işaretle. Test kanıtını ve kalan sınırlamaları kaydet.

## Oturum sonunda

Her geliştirme oturumunun sonunda [BACKLOGS.md](BACKLOGS.md) içindeki görev durumlarını ve **Güncel ilerleme (Current Progress)** bölümünü birlikte güncelle. Aktif aşamayı, mevcut görevi, son tamamlanan işi, sonraki görevi, varsa engelleri ve güncelleme tarihini (`YYYY-MM-DD`) kontrol et. Mevcut görev yarım kaldıysa nereden devam edileceğini aynı satırda belirt. İlerlemeyi yalnızca bu dosyada tut.
