# Pawser çalışma mimarisi

Bu belge planlanan bileşenlerin sınırlarını tanımlar. Modül adları taslaktır. Kararların durumu [ADR kayıtlarında](../ADR.md) yer alır.

## Bir hareketin izlediği yol

1. Oturum adaptörü işaretçinin konumunu ve güncel ekran düzenini alır. Zamanı tekdüze artan ortak bir zaman eksenine, koordinatları mantıksal masaüstü birimlerine dönüştürür.
2. Motor önce yaşam döngüsünü ve geçerli yetenekleri kontrol eder. Hız, yön, hareket geçmişi ve varsa düğme durumundan davranışı seçer.
3. Animasyon bileşeni uygun klibi ve kareyi seçer. Yerleşim hesabı karakteri tıklama noktasının dışına taşır. Ekran kenarında sığmıyorsa uygun tarafa geçirir.
4. Çizici karakteri ilgili çıkışın ölçeğinde gösterir, önceki konumu temizler. Motorun yeni bir kareye ihtiyacı yoksa bir sonraki olayı veya zaman aşımını bekler.

Örneğin kullanıcı fareyi basılı tutarak iki monitör arasında hareket ettiğinde düğme durumu korunur. Çizici değişse bile animasyon başa dönmez. Bağlantı koparsa tutunma iptal edilir.

## Bileşenler

| Bileşen | Sorumluluk | Sınır |
|---|---|---|
| `pawser-core` | Mantıksal konumlar, zaman, yetenekler ve davranış geçişleri | Rust standart türleri ve taşınabilir veri. Pencere sistemi, dosya yolu ve IPC bağımlılığı yok. |
| `pawser-animation` | Klipler, zamanlama, yön, kare ve yerleşim | Görüntü yüzeyi oluşturmaz. Saat testte dışarıdan verilir. |
| `pawser-platform` | Oturum, olay kaynağı ve çizici sözleşmeleri | İşletim sistemine özgü nesneleri çekirdeğe taşımaz. |
| `pawser-daemon` | Oturumu başlatma, yapılandırma, karakter yükleme, kontrol, ses ve kapanış | Girdi geçmişini diske yazmaz. |
| `pawser-i18n` | Sistem dilini çözümleme ve yerel mesajları Fluent ile biçimlendirme | Ayarlar penceresini başlatmaz. Davranış motoru çevrilmiş metin almaz. |
| `pawser-renderer` | Görselleri önbelleğe alma ve bağımsız yüzeye çizme | Davranışa veya tıklama noktasına karar vermez. |
| Linux adaptörleri | X11, KWin, Wayland yüzeyleri ve GNOME Shell bağlantısı | Sistem olaylarını ortak türlere çevirir. |
| Ayarlar | Tercihler, yetenekler, hata açıklaması ve duraklatma | Kapanınca arka plan takibi sürer. |

Dil seçicisi denetimli bir React bileşenidir. PW-014 kapsamında ayarlar katmanı `system`, `en` veya `tr` tercihini saklayacak ve değişikliği arka plan sürecine bildirecek. Sistem dili izlenirken React sağlayıcısına yerel sürecin algıladığı dil aktarılacak. [Dil sözleşmesi ve örnekler](../locales/README.md).

İlk Cargo çalışma alanına yalnızca ilk çalışan akışın gerektirdiği paketleri ekle. Bir bileşenin ayrı bir crate veya süreç olması için bağımsız derlenme ya da bağımlılık sınırı gibi somut bir neden olmalı.

## Platform sözleşmesi

| Arayüz | Girdi ve çıktı |
|---|---|
| `PlatformBackend` | Oturum türü, masaüstü, ekranların mantıksal sınırları ve ölçekleri, yetenekler ve değişiklik nedenleri |
| `InputProvider` | Konum, basma, bırakma, kaydırma, kaynak bağlantısı ve zaman damgası |
| `OverlayRenderer` | Poz, kare kimliği, çıkış, hedef dikdörtgen ve görünürlük. Yüzey kaybını geri bildirir. |

**Yetenekler** — `position`, `pass_through_overlay`, `buttons` ve `scroll`. İlk ikisi zorunludur. Diğerleri bağımsız açılır. Bir kaynak yeniden bağlandığında eski hareket örneklerini ve basılı düğmeleri sil. Yeni oturum için ilk geçerli konumu bekle.

### Linux yolları

| Oturum | Konum ve giriş | Görüntü |
|---|---|---|
| KDE ve GNOME, yerel X11 | x11rb üzerinden kök konumu, XI2 ile hareket, düğme ve kaydırma. Aynı tekerlek olayını iki kanaldan sayma. | Saydam, odak almayan yüzey. Shape giriş bölgesi boş. |
| KDE Wayland | KWin betiğinde `workspace.cursorPosChanged`. Uyumlu C++ eklentisinde `InputEventSpy` ile ek tepkiler. Hareket için tek yetkili kaynak seç. | smithay-client-toolkit ile çıkış başına Layer Shell. Boş giriş bölgesi, klavye etkileşimi kapalı. |
| GNOME Wayland | GJS eklentisi ve `Meta.CursorTracker`. Düğme ve kaydırma ayrı sınanır. | GJS içinde giriş almayan Clutter aktörü. Önceden yüklenen görseller kullanılır. |

Oturum değişkenleri ilk ipucudur. Gerçek bağlantıyı ve gereken yetenekleri doğrula. Hem `DISPLAY` hem `WAYLAND_DISPLAY` varsa sırf X11 bağlantısı açıldığı için X11'i seçme. Desteklenmeyen masaüstlerinde otomatik olarak en yakın adaptörü deneme.

### KDE Wayland konum kaynağı

[Oturum seçimi](../crates/pawser-daemon/src/session.rs) masaüstü ve oturum ipuçlarını birlikte değerlendirir. [KWin bağlantısı](../crates/pawser-daemon/src/kwin.rs) Wayland soketinin karşı ucunu KWin'in D-Bus sahibiyle karşılaştırır. Plasma soketi üst süreçten devraldıysa Linux üzerinde başlatıcının çalıştırılabilir dosyası ve doğrudan ebeveyn ilişkisi denetlenir. Doğrulama yapılamazsa bağlantı açılmaz.

Konum ve komut satırı denetimi aynı oturum bağlantısında ayrı D-Bus arayüzleri kullanır. Denemede iki arayüz için de Rust `dbus` kitaplığı kullanıldı. ADR-004'te önerilen zbus değerlendirmesi açık. Oturumda yalnızca bir süreç `org.pawser.Daemon` adını alır. [Geçici betik](../crates/pawser-daemon/src/pointer.js) doğrudan bu sürecin benzersiz D-Bus adresine eşzamansız çağrı yapar. Alıcı yalnızca doğruladığı KWin bağlantısından gelen konumları kabul eder. Çağrı yanıtı beklenirken gelen hareketler için tek bir bekleme bayrağı tutulur. Yanıt gelince en son konum okunur. Bu yöntem ara hareketleri atlayabilir. Mesafeye ve hızlı yön değişimlerine dayalı tepkiler ayrıca sınanmalıdır.

İlk konum gelmeden bağlantı hazır sayılmaz. Betik saniyede bir konumsuz canlılık çağrısı yapar. Bu çağrı çekirdekte hareket üretmez. Dört saniye boyunca kaynaktan haber alınmazsa süreç `SourceLost` ile pozu temizler ve çıkar. Betik yeniden bağlanmak için yeni süreçle yüklenir. Otomatik yeniden bağlanma henüz uygulanmadı.

### Denetim ve ekran kilidi

[Komut satırı istemcisi](../crates/pawser-daemon/src/control.rs) etkin oturumda `org.pawser.Daemon` hizmetinin `/Pawser` yoluna `org.pawser.Control` arayüzüyle ulaşır. `Status`, `Pause`, `Resume` ve `Quit` yöntemleri argüman almaz. Yanıt yalnızca durum kimliğidir. İstemci bu kimliği kendi dilinde gösterir. Durum sorgusu KWin betiğini başlatmaz.

[Kilit izleyicisi](../crates/pawser-daemon/src/lock.rs) önce `org.freedesktop.ScreenSaver` (`/ScreenSaver`), yoksa GNOME oturumları için `org.gnome.ScreenSaver` (`/org/gnome/ScreenSaver`) hizmetinin sahibini belirler, `ActiveChanged` sinyaline abone olur ve `GetActive` ile başlangıç durumunu okur. Yalnızca bu sahibin sinyalleri kabul edilir. Hizmet kaybolursa, sahibi değişirse veya durum okunamazsa takip kapanır.

Elle duraklatma ile kilit durumu bağımsızdır. İkisinden biri etkinleştiğinde motor konumu unutur, çizim yüzeyi kaldırılır ve KWin betiği boşaltılır. Denetim ve kilit mesajları alınmaya devam eder. İki engel de kalkınca süreç önce kilit durumunu yeniden sorgular. Her yeni konum betiği ayrı bir D-Bus nesne yolu kullanır. Böylece kuyrukta kalmış eski konumlar yeni oturuma taşınmaz.

### KDE Wayland çizim yüzeyi

[Wayland adaptörü](../crates/pawser-daemon/src/overlay.rs) KWin için doğrulanan soketi kullanır. Layer Shell yüzeyi üst katmanda 64 × 64 mantıksal piksel kaplar. İlk tampon bağlanmadan önce boş bir giriş bölgesi atanır, klavye etkileşimi kapatılır ve KWin'in boyut onayı beklenir. Boş bölge yerine geçersiz bir bölge veya varsayılan giriş alanı kullanılmaz. Yüzey kurulamazsa ya da kapanırsa süreç çıkar.

Ortak motorun seçtiği kare değiştiğinde tiny-skia görseli saydam zemine çizer. Adaptör önceden çarpılmış renkleri Wayland ARGB8888 biçimine dönüştürür. İki paylaşımlı bellek tamponu kullanılır. İkisi de meşgulse o güncelleme atlanır. Yalnızca konum değiştiğinde aynı tampon korunur ve yüzeyin kenar uzaklıkları güncellenir.

### Çıkış seçimi ve ölçek

[Ortak yerleşim hesabı](../crates/pawser-animation/src/placement.rs) işaretçiyi her çıkışın mantıksal başlangıcına göre değerlendirir. Sol ve üst sınırlar dahildir. Sağ ve alt sınırlar komşu çıkışa aittir. Solda yeterli yer kalmazsa Mochi işaretçinin sağına geçer. Tıklama noktasıyla yüzey arasında en az sekiz mantıksal piksel bırakılır. Geçerli yerleşim bulunamazsa yüzey kaldırılır.

Wayland adaptörü XDG Output üzerinden mantıksal konum ve boyutu izler. İşaretçinin bulunduğu ilk uygun çıkışa tek bir Layer Shell yüzeyi bağlar. Çıkış değiştiğinde eski yüzeyi kaldırır ve yenisini aynı animasyon zaman çizelgesinde açar. Çıkış veya yüzey kapanırsa artık o yüzeye çizilmez.

Kesirli ölçek ve Viewporter birlikte sunulduğunda KWin'in bildirdiği ölçek 120 birim üzerinden hesaplanır. %100 için 64 × 64, %150 için 96 × 96 piksellik tampon aynı 64 × 64 mantıksal alana çizilir. Bu protokoller birlikte yoksa çıkışın tam sayı ölçeği kullanılır.

### Yerel X11 adaptörü

[Ortak X11 adaptörü](../crates/pawser-daemon/src/x11.rs) yalnızca `XDG_SESSION_TYPE=x11`, geçerli bir `DISPLAY` ve `WAYLAND_DISPLAY` yokluğunda seçilir. Bağlantı açıldığında `XWAYLAND` uzantısı sorgulanır; uzantı mevcutsa adaptör çalışmayı reddeder.

Çizim penceresi açılmadan önce üç koşul zorunlu tutulur: 32 bit ARGB TrueColor görsel, `XShape >= 1.1` (`SK::INPUT`) desteği ve `XFixes` üzerinden izlenen etkin `_NET_WM_CM_S<ekran>` birleştiricisi. Pencere `override_redirect` olarak oluşturulur, haritalanmadan önce boş giriş bölgesi atanır ve `shape::get_rectangles` yanıtının boş olduğu doğrulanır. Oturum ortasında birleştirici kapanırsa pencere hemen yok edilir.

Konum takibi `XInput2` `RawMotion` (yoksa periyodik `QueryPointer`) ve kök konum sorgusuyla yapılır; işaretçi veya klavye yakalanmaz. Ekran sınırları `XRandR` üzerinden, ölçek `RESOURCE_MANAGER` içindeki `Xft.dpi` değerinden okunur ve ortak [yerleşim hesabına](../crates/pawser-animation/src/placement.rs) bağlanır. Komut satırı denetimi ve ekran kilidi aynı D-Bus sözleşmesini paylaşır.

### Olay akışı ve hata yönetimi

- Kontrol kanalı durum sorgulama, tercih güncelleme, duraklatma, devam ve çıkışı kapsar. Linux taşıma yöntemi çekirdeğin dışında kalır. Gerçek konumlar genel D-Bus sinyali olarak yayımlanmaz.
- Eklentiler masaüstü iş parçacığını bekletmez. Bekleyen hareket örnekleri sınırlı tutulur. Aynı kare içinde yön değişimi ve mesafe bilgisi korunur. Düğme sınırları üzerinden hareket birleştirilmez. Kuyruk taşarsa basılı durum temizlenir ve yeni durum istenir.
- Konum olayının gelmemesi tek başına kesinti sayılmaz. Durağan fare Mochi'yi uyutur. Kaynak kaybı bildirimi karakteri gizler. Düğme kaynağı tek başına giderse normal takibe dönülür.
- Kullanıcı duraklatması, ekran kilidi ve bağlantı durumu bağımsız saklanır. Görünürlük için oturum açık, kullanıcı takibi etkin, konum güncel ve yüzey güvenli olmalı. Yeniden bağlanma duraklatmayı kaldırmaz.
- Ayarlar TOML ve serde ile denenebilir. Kaydetmeden önce doğrula, geçici dosya üzerinden atomik değiştir. Geçersiz ayarda son geçerli değere veya güvenli varsayılana dön. Ses için rodio adayı kullanılabilir. Ses aygıtı kaybı takibi durdurmaz.

## Davranış önceliği

| Durum | Kural |
|---|---|
| Gizli | Kilit, duraklatma, kayıp konum kaynağı veya güvenli yüzey eksikliği tüm görsel tepkilerden önce gelir. |
| Tutunma | Basılı hareket eşiği aşılırsa pati iptal edilir. Bırakma, iptal veya kaynak kaybında biter. |
| Tek seferlik tepki | Eşik aşılmadan bırakma pati üretir. Kaydırma ve sallama tepkileri azaltılmış hareket tercihine uyar. Tepki bitince güncel hareket durumuna dönülür. |
| Takip | Hız eşiklerinde sık geçişi önlemek için koşuya giriş ve çıkış eşikleri ayrılır. |
| Dinlenme ve uyku | Yapılandırılmış süreler geçince sırayla başlar. İlk yeni hareket bekleyen uyku karesini iptal eder. |

Eşikler ve süreler ilk animasyon denemesinden sonra sabitlenecek. Testler yapılandırılan eşiklerin hemen önünü, eşitlik durumunu ve hemen sonrasını kapsamalı.
