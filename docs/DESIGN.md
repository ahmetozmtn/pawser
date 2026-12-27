# Pawser karakter tasarım rehberi

![İlk karakter konsepti. Üstte Mochi'nin yürüyüş, pati ve uyku pozları. Altta Luna, Biscuit ve Mallow.](concepts/pawser-pets-v1.png)

Bu çizim onaylanan görsel yönü gösterir. Üretim için pozlar ayrı, saydam ve ortak ölçekte hazırlanacak. İlk hedef, Mochi'yi 32 pikselde bile kuyruğundan ve başındaki turuncu lekeden tanıyabilmek.

## Karakter kadrosu

| Karakter | Ayırt edici biçim | Hareket fikri |
|---|---|---|
| **Mochi** · varsayılan | Krem gövde, tek kulağa uzanan turuncu leke, beyaz patiler, krem uçlu kıvrık kuyruk | Koşarken kuyruğu yaylanır, uyurken burnunu kuyruğuna gömer. |
| **Luna** | Füme tüy, beyaz çoraplar ve açık renk ağız çevresi | Durduğunda başını yana eğip işaretçiyi izler. |
| **Biscuit** | Bal rengi corgi, büyük kulaklar, kısa bacaklar ve beyaz alın çizgisi | Hareketten önce ön patilerini yere uzatıp oyun selamı verir. |
| **Mallow** | Beyaz tavşan, biri kıvrık iki uzun kulak, küçük yuvarlak kuyruk | Adım yerine küçük sıçramalar yapar. Kulaklar inişi biraz geriden izler. |

## Çizim ilkeleri

- Yuvarlak gövde, kısa uzuvlar, sıcak koyu kahverengi kontur ve az sayıda renk alanı kullan. En küçük ölçekte gözler, kulaklar ve patiler birbirinden seçilebilsin.
- Gözlerde küçük bir ışık noktası, yanaklarda hafif pembe ve sade bir ağız yeterli. Küçük boyutta önce ince detaylardan vazgeç. Karakterin siluetini koru.
- Sol ve sağ pozları yan yana incele. Tek taraflı leke ve kıvrık kulak gibi işaretler dönüşte karakterin anatomisiyle tutarlı kalsın.
- Ekran kenarında yer değiştirirken gövde tıklama noktasını örtmesin. Piksel yoğunluğu değiştiğinde görünen boyut ve zemin çizgisi sabit kalsın.
- Parlak flaş, sürekli parçacık yağmuru veya tekrarlayan büyük sıçramalar kullanma. Azaltılmış harekette küçük poz geçişleri tercih et.

## Mochi'nin ilk animasyon seti

| Klip | Poz ve geçiş | Aşama |
|---|---|---|
| `idle` | Kuyruk hafifçe kıvrılır, gözler ara sıra kırpılır. | M1 |
| `walk`, `run` | Patiler sırayla yere basar. Koşuda gövde uzar, hız azaldığında yürüyüşe geçer. | M1 |
| `sleep`, `wake` | Kıvrılarak uyur. Yeni hareket geldiğinde kulaklar kalkar ve takibe hemen döner. | M1 |
| `swat`, `hold` | Kısa basışta pati uzatır. Sürüklemede tutunur, bırakınca toparlanır. | M2 |
| `roll`, `dizzy` | Kaydırmada yuvarlanır, hızlı yön değişiminde kısa süre şaşırır. | M2 |

## Teslim kontrolü

1. Şeffaf PNG karelerinin çevresinde krem fon veya renkli hale kalmamalı. Işık ve gölge yönü kareler boyunca tutarlı olmalı.
2. Her klipte kare sırası, süre, döngü bilgisi ve gövde referans noktası tanımlanmalı. Geçişte ayaklar sebepsiz yere kaymamalı.
3. 32, 48 ve 64 mantıksal pikselde açık, koyu ve karmaşık zemin üzerinde kontrol et. Hareketsiz kare ve döngüyü ayrı incele.
4. Karakterin kaynağını ve kullanım koşullarını paketle birlikte belgeleyip [görsel testi](TESTING.md) kaydet. Referans ürünün çizimlerini veya animasyon karelerini pakete ekleme.
