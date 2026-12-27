# Mochi

Pawser için [onaylı karakter rehberine](../../../docs/DESIGN.md) bakılarak çizilen özgün vektör şekilleri [üretim betiğinde](../../../tools/mochi.py) bulunur. Çizimler, PNG kareleri ve [klip tanımı](pet.json) projenin [MIT lisansı](../../../LICENSE) kapsamındadır. Üçüncü taraf animasyon karesi kullanılmadı.

## Klipler

Her kare 128 × 128 piksel, 8 bit RGBA PNG'dir. Sol üst köşe başlangıçtır. Tüm kliplerdeki `anchor` değeri [64, 118] gövdenin altındaki ortak zemin noktasını belirtir. Boyut değiştiğinde referans noktası da kareyle aynı oranda ölçeklenir. `frames` dizisi oynatma sırasını, `duration_ms` her karenin milisaniye cinsinden süresini verir. `left` ve `right` aynı pozun iki yönüdür. Turuncu lekeyi aynı kulakta tutmak için yön değişiminde ilgili dosyayı kullan.

| Klip | Hareket | Süre | Döngü |
|---|---|---:|---|
| idle | Kuyruk hareketi ve göz kırpma | 2500 ms | Evet |
| walk | Sırayla basan patiler | 720 ms | Evet |
| run | Uzayan gövde ve yaylanan kuyruk | 440 ms | Evet |
| rest | Yarı kapalı gözlerle dinlenme | 1900 ms | Evet |
| sleep | Kıvrılmış kuyruk ve nefes | 2600 ms | Evet |
| wake | Kulakları kaldırma ve doğrulma | 250 ms | Hayır |
| swat | Kısa basışta pembe patili vuruş | 320 ms | Hayır |
| hold | Sürüklemede iki ön patiyle tutunma | 560 ms | Evet |
| roll | Kaydırmada 360° yuvarlanma | 480 ms | Hayır |
| dizzy | Hızlı yön değişiminde şaşırma | 640 ms | Hayır |

## Üretim ve görsel kontrol

Kareler depoda hazırdır. Çizimi değiştirirsen Python 3 ve librsvg'nin `rsvg-convert` aracıyla proje kökünde `python3 tools/mochi.py` çalıştır. Bu işlem PNG'leri ve klip tanımını yeniden yazar.

[T02](../../../docs/TESTING.md) önizlemesi için WebP destekli Pillow ile `python3 tools/preview_mochi.py` çalıştır. `target/mochi/` dizininde her klip için bir hareketli WebP ve tüm pozları karşılaştırmak için `poses.png` oluşur. Satırlar açık, koyu ve desenli zeminleri gösterir. Her yönde soldan sağa 32, 48 ve 64 piksel kullanılır. Uyanma klibi tek sefer oynar.

Eksik kare denemesi için paketin geçici bir kopyasından bir PNG çıkar. [Doğrulama komutunda](../../../README.md) bu kopyanın dizinini kullan. Komut sıfırdan farklı kodla çıkmalı ve eksik dosyanın adını bildirmeli.
