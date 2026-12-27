# Pawser mimari karar kayıtları

Bu dosya kararların gerekçesini tutar. Bileşenlerin birlikte nasıl çalışacağı [mimari belgede](docs/ARCHITECTURE.md), kullanıcıya etkileri [PRD'de](PRD.md) anlatılır.

**Kabul edildi** proje yönünü, **öneri** uygulama veya ölçümle doğrulanacak seçimi ifade eder. Kabul edilmiş bir karar değişirse yeni numara ver, eski kayda yeni kararı bağla ve eski gerekçeyi koru.

| Kayıt | Durum | Karar |
|---|---|---|
| ADR-001 | Kabul edildi | Ortak davranış motoru ve platform adaptörleri |
| ADR-002 | Kabul edildi | Sistem imlecinin yanında giriş almayan karakter |
| ADR-003 | Kabul edildi | Dört Linux oturumu için üç entegrasyon |
| ADR-004 | Öneri | Rust süreci, ayrı ayarlar uygulaması ve süreçler arası iletişim |
| ADR-005 | Öneri | Veri tabanlı karakter paketleri ve 2D çizim |
| ADR-006 | Kabul edildi | Türkçe ve İngilizce için çevrimdışı dil kaynakları |

## ADR-001 — Ortak motor ve platform adaptörleri

27 Aralık 2026 · Kabul edildi

**Bağlam.** Linux ile başlıyoruz. Windows ve macOS eklendiğinde hareket kurallarının aynı kalmasını istiyoruz. GNOME Shell ile bağımsız pencereler farklı çizim ortamlarına sahip.

**Karar.** Davranış ve animasyon zamanlamasını platformdan bağımsız Rust çekirdeğinde tut. Motor olay ve zaman alır, konum, yön, animasyon pozu ve sonraki güncelleme zamanını üretir. Oturum keşfini, giriş kaynaklarını ve çizimi adaptörler üstlenir.

**Alternatif ve sonuç.** Her masaüstünde bağımsız hareket mantığı yazmak ilk denemeyi hızlandırırdı. Zamanla farklı uyku, hız ve tıklama davranışları oluşurdu. Ortak motor için olayların normalleştirilmesi ve sahte saatle tekrar oynatma testleri gerekir. Henüz kullanılmayan işletim sistemleri için boş modül açılmaz.

## ADR-002 — Sistem imlecini koruma

27 Aralık 2026 · Kabul edildi

**Bağlam.** Metin seçme, bağlantı, yeniden boyutlandırma ve sürükleme imleçleri kullanıcıya bağlam verir. Hareketi yumuşatılan bir karakter gerçek tıklama noktasının gerisinde kalabilir.

**Karar.** Sistemin işaretçisi görünür kalır. Karaktere ayrı bir görsel konum verilir. Çizim yüzeyi giriş veya klavye odağı almaz. Bu koşul sağlanamıyorsa masaüstü çizimi kapanır.

**Alternatif ve sonuç.** Sistem imlecini tamamen değiştirmek ek izin, geri yükleme ve uyumluluk sorunları doğurur. Karakteri yanında çizmek özgün imleci korur. Kontrast ve ekran kenarında yerleşim ayrıca test edilir.

## ADR-003 — Linux oturumlarına göre entegrasyon

27 Aralık 2026 · Kabul edildi

**Bağlam.** [İzole KWin deneyinde](docs/fizibilite.md) yerel konum değişirken XWayland sorgusu beş hedefte aynı noktayı verdi. Üst katman açabilmek tek başına global konum sağlamıyor.

**Karar.** Yerel KDE X11 ve GNOME X11 aynı X11 adaptörünü kullanır. Wayland üzerinde KDE için KWin, GNOME için Shell eklentisi kullanılır. Konum, düğme, kaydırma ve çizim desteği ayrı ayrı değerlendirilir. XWayland, Wayland genelinde konum kaynağı sayılmaz.

**Alternatif ve sonuç.** Yalnızca X11 yolunu kullanmak geliştirmeyi kısaltırdı fakat yerel Wayland pencerelerinde takibi bozabilirdi. Üç entegrasyonun bakım maliyetini kabul ediyoruz. KWin'in yerel eklentisi isteğe bağlı kalır. GNOME Shell sürümleri için ayrı doğrulama yapılır.

## ADR-004 — Çalışan süreçler ve iletişim

27 Aralık 2026 · Öneri · PW-004, PW-012 ve PW-014 ile değerlendirilecek

**Bağlam.** Ayarlar kapalıyken de takip sürmeli. KWin ve GNOME Shell içindeki uzun işlemler tüm masaüstünü etkileyebilir.

**Karar adayı.** Rust arka plan süreci durumu yönetir. Tauri 2, React ve TypeScript kullanan ayarlar uygulaması istek üzerine açılır ve kapandığında sonlanır. Linux denetim kanalında kullanıcı oturumunun D-Bus bağlantısı ve zbus denenir. Kontrol komutları, giriş örnekleri ve çizim çıktısı ayrı sözleşmelere sahiptir.

**Alternatif ve sonuç.** Tüm sistemi sürekli çalışan bir WebView içinde tutmak arka plan maliyetini artırabilir. Süreç ayrımı ise bağlantı kaybı, sürüm uyumu ve gecikme yönetimi gerektirir. Hızlı olayların taşınma yöntemi açık. Özellikle GNOME üzerinde gidiş dönüş süresi ve yoğun hareket sırasında kuyruk büyümesi ölçülmeden protokol sabitlenmez.

## ADR-005 — Karakter verisi ve çizim

27 Aralık 2026 · Öneri · PW-002, PW-003 ve PW-015 ile değerlendirilecek

**Bağlam.** Küçük boyutta okunaklı, kişiliği olan karakterler istiyoruz. Aynı karakterin farklı çizim ortamlarında aynı pozu vermesi gerekiyor.

**Karar adayı.** İlk formatta JSON tanımı ve saydam PNG kareleri kullan. Rust tarafında tiny-skia, GNOME'da Clutter ile çiz. Kare seçimini ortak motor yapsın. Çiziciye önceden yüklenmiş görselin kimliğini ve dönüşümünü ilet. Karakter verisi kod çalıştırmasın.

**Alternatif ve sonuç.** İskelet animasyonu daha esnek, GPU çizimi yüksek yükte daha verimli olabilir. İlk karakterde kare maliyeti, bellek, küçük boyut okunaklılığı ve ölçekleme ölçülecek. Hedefler karşılanmazsa bu kararı yeni verilerle gözden geçir.

## ADR-006 — Dil desteği

27 Aralık 2026 · Kabul edildi

**Bağlam.** Durum mesajları, ayarlar penceresi kapalıyken de kullanıcının dilinde gösterilmeli. Topluluk yeni diller ekleyebilmeli.

**Karar.** Rust tarafında Fluent, React tarafında react-i18next kullan. [Dil kaynaklarını](locales/README.md) uygulamayla birlikte dağıt. İlk diller Türkçe ve İngilizce. Sistem dilini izleme tercihi `system` olarak korunur. Açık bir dil seçimi sistem dilinden önce gelir. Eksik metinler İngilizceye döner.

**Alternatif ve sonuç.** Tüm metinleri React içinde çevirmek yerel komutları arayüze bağımlı kılardı. İki kitaplık kendi metinlerini biçimlendirir. Yeni dil eklerken iki katalog da güncellenir. Masaüstü bağlantısı kurulduğunda ortak tercih ayarlarda tek kez saklanacak.
