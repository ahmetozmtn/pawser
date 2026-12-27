# Pawser için masaüstü fizibilitesi

27 Aralık 2026 · Teknik araştırma ve KWin deneyi

> Bu belge ilk araştırmayı ve o tarihteki seçenekleri korur. Güncel Linux kapsamı KDE Plasma ve GNOME'un X11 ve Wayland oturumlarıyla sınırlıdır. Ürün kapsamı için [PRD](../PRD.md), uygulama sırası için [iş listesi](../BACKLOGS.md) geçerlidir.

**Linux ile başlayalım.** İlk sürümde sistem işaretçisini koruyup karakteri yanında çizelim. Tek bir davranış motoru kullanalım. İşaretçiyi izleme, en üst katmana çizme ve gerekirse sistem işaretçisini gizleme işlerini ayrı ayrı sınayalım. İlk ikisi çalışmadığında kullanıcıya açıkça hangi işlevin eksik olduğunu gösterelim.

Dağıtımlar arasında aynı kaynak kodunu kullanmak gerçekçi. Her Wayland oturumunda aynı özellikleri tek bir uygulama paketiyle sunamayız. En önemli maliyet, masaüstü bileşenlerinin sürümleri değiştikçe entegrasyonları çalışır tutmak.

## Referanslardan çıkarılan ürün kapsamı

[Cat Cursor](https://www.catcursor.space/) masaüstü genelinde takip, tıklama, sürükleme, kaydırma, sallama, uyuma, ses ve özelleştirme sunuyor. Tıklama noktasını pati veya noktayla gösterme ve mevcut işaretçiyi koruma seçenekleri var. Üretici Linux için X11 ile KDE ve GNOME üzerindeki Wayland oturumlarını listeliyor. Ekran görüntüsünden dışlama özelliğini Windows ve Mac için belirtiyor. [Gizlilik sayfası](https://www.catcursor.space/privacy.html) hareket, düğme, tekerlek ve ses tuşu verilerinin anlık kullanıldığını bildiriyor.

[Playground](https://cat-cursor-xi.vercel.app/) sayfa içindeki etkileşimle animasyon incelemeyi birleştiriyor. Sayfanın yayımlanmış HTML ve JavaScript içeriğinde Canvas, işaretçi olayları, hareket klipleri ve iskelet görünümü var. Bu, kendi animasyon aracımız için iyi bir örnek. Web sayfası tarayıcı dışındaki fareyi izleyebildiğimizi kanıtlamıyor. Ticari masaüstü paketini çalıştırmadım ve hangi sistem API’lerini kullandığını varsaymadım.

| Pawser davranışı | Gerekli veri | Destek eksikse |
|---|---|---|
| Yönelme, yürüme, koşma, sallanınca tepki | Zaman damgalı konumlar | Yalnızca önizleme penceresinde çalışır |
| Dinlenme, uyku ve uyanma | Hareket süresi ve konum kaynağının durumu | Kaynak kesilince karakter gizlenir |
| Pati atma ve tutunma | Basma, bırakma, hareket eşiği | Bu tepkiler kapatılır |
| Yuvarlanma | Dikey ve yatay kaydırma, mümkünse kaynağı | Hareket ve tıklama çalışmaya devam eder |
| Gerçek işaretçinin yerini alma | Güvenilir gizleme, konum, özgün şekle geri dönüş | Sistem işaretçisi korunur |
| Duraklatma | Ayarlar menüsü, desteklenirse [GlobalShortcuts](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html) | Menü ve komut satırı çalışır |

Basıp hareket ettirmek bir sürükleme tahmini verir. Dosya taşındığını veya seçilen metni bilmemiz gerekmez. Uyku, fare hareketsizliğini ifade eder. Kullanıcının klavyede yazıp yazmadığını izlemeyelim. Ses tuşları yerine ileride sistem ses seviyesi değişimine tepki verilebilir. İki olay farklı anlam taşır.

## Bu makinede sınananlar

Çalışma alanı başlangıçta boştu. Yerel ortam CachyOS, KDE Plasma ve KWin 6.8.1, Qt 6.12.0, Wayland, XWayland 24.1.14. Fiziksel ekranlar 1920×1080 ve 1366×768, ikisi de %100 ölçekli. Oturumun sunduğu protokollerde `zwlr_layer_shell_v1` sürüm 5 var. `ext_image_copy_capture_manager_v1` görünmedi.

**Düzenek.** Ayrı bir kullanıcı D-Bus oturumu, geçici yapılandırma dizinleri ve `kwin_wayland --virtual` ile yan yana iki 800×600 çıkış oluşturdum. Test betiğini ve C++ gözlemci eklentisini yalnızca o örnekte çalıştırdım. İlk çıkışta tam ekran GTK 4 penceresi ile üstünde giriş bölgesi boş ve klavye etkileşimi kapalı bir Layer Shell yüzeyi açtım. Sanal oturuma sentetik hareketler gönderdim. Aynı sırayı üç kez tekrarladım.

| Gözlem | Üç tekrarda da sonuç |
|---|---|
| KWin betiği, `workspace.cursorPosChanged` ve D-Bus | Beş hedefi doğru bildirdi. Ekran sınırında (799, 280) konumundan (805, 280) konumuna geçti. |
| Aynı oturumda XWayland kök penceresi, `XQueryPointer` | (120, 150), (799, 280), (805, 280), (1172, 250), (440, 320) hedeflerinin beşinde de (800, 300) döndü. |
| KWin C++ eklentisi, `InputEventSpy` | (440, 320) konumunda sol tuşa basmayı, (460, 338) konumuna hareketi, bırakmayı ve ardından 15 birimlik dikey eksen olayını bildirdi. |
| Alttaki uygulama | GTK tıklamayı ve hareketi bildirdi. Wayland protokol kaydında basma, hareket, bırakma ve kaydırma görüldü. Üst katman tıklamayı almadı. |

**Sınır.** GTK testindeki üst yüzeyin giriş davranışını sınadım. Son karakter çizimi, saydamlık kalitesi, gerçek touchpad hareketleri, uygulama düzeyinde içerik kayması, gecikme, pil tüketimi veya işaretçi gizleme ölçülmedi. İkinci ekranda konum geçişi doğrulandı, iki ekrana aynı anda çizim sınanmadı. KWin’in sanal ekranı bir hipervizör testi sayılmaz. XWayland sonucu yerel Xorg hakkında olumsuz bir sonuç vermez.

## Linux destek matrisi

| Oturum | Önerilen yol | Kanıt ve risk |
|---|---|---|
| KDE Plasma, Wayland | [KWin betiği](https://develop.kde.org/docs/plasma/kwin/api/) ile konum ve bağımsız Layer Shell yüzeyi. Daha fazla tepki için dar kapsamlı [InputEventSpy](https://github.com/KDE/kwin/blob/master/src/input_event_spy.h) eklentisi. | Konum ve olaylar sınandı. [KWin eklenti sözleşmesi](https://github.com/KDE/kwin/blob/master/src/plugin.h) her yeni sürüm için yeniden derleme gerektiriyor. Uyuşmazlıkta betikle takip devam etmeli. |
| Yerel X11, çeşitli WM ve DE’ler | [XQueryPointer](https://man.archlinux.org/man/extra/libx11/XQueryPointer.3.en) ile kök koordinatı, [XI2.1+](https://www.x.org/releases/current/doc/inputproto/XI2proto.txt) ile düğme ve hareket olayları, [Shape](https://www.x.org/archive/X11R7.5/doc/Xext/shape.pdf) ile boş giriş alanı. | Geniş kapsam için iyi aday. Gerçek Xorg’da test gerekli. Pencere birleştirme kapalıysa alfa saydamlığı ve üstte kalma değişebilir. Tekerlek ile hassas kaydırma çift sayılmamalı. |
| GNOME, Wayland | [Shell eklentisi](https://gjs.guide/extensions/overview/architecture.html), [Meta.CursorTracker](https://mutter.gnome.org/meta/method.CursorTracker.get_pointer.html) ve giriş almayan Clutter aktörü. | Konum ve çizim için güçlü aday. Tuş ve tekerlek olaylarının uygulamalara ulaşması sürüm başına sınanmalı. [GNOME 51 değişiklikleri](https://gjs.guide/extensions/upgrading/gnome-shell-51.html) sürüm bakımını gösteriyor. [oneko-wayland](https://github.com/Disco-Chef/oneko-wayland) bağımsız bir örnek. |
| Hyprland | Hızlı deneme için [cursorpos](https://wiki.hypr.land/configuring/core/advanced-configuration/using-hyprctl/), sürekli çalışma için [fare olaylarını](https://github.com/hyprwm/Hyprland/blob/main/src/event/EventBus.hpp) gözleyen uyumlu eklenti. Çizim Layer Shell ile yapılabilir. | Komutlar eşzamanlı işleniyor. Her karede komut çalıştırmak takılma riski taşır. Eklenti uyumu ayrıca sınanmalı. |
| Sway ve diğer wlroots tabanlı ortamlar | [Çıkış başına imleç oturumu](https://wayland.app/protocols/ext-image-copy-capture-v1) ve Layer Shell birlikte denenebilir. | [Sway](https://github.com/swaywm/sway/blob/master/sway/server.c) ve [wlroots](https://gitlab.freedesktop.org/wlroots/wlroots/-/blob/master/types/ext_image_capture_source_v1/output.c) geliştirme kaynaklarında bu yol var. İncelenen wlroots uygulaması görünür donanım imlecine bağlı. Yazılım imlecinde ve VM’de ayrıca sınanmalı. Düğme ve tekerlek sağlamaz. |
| niri | [Geliştirme dalında](https://github.com/niri-wm/niri/blob/main/src/niri.rs) imleç konumunu görüntüden bağımsız güncelleyen kod var. Kurulu sürümde çıkış kaynağı ve imleç oturumu sınanmalı. | Deneysel takip adayı. Protokolün listelenmesi veya geliştirme dalındaki kod, dağıtılan sürümün çalıştığını kanıtlamaz. |
| COSMIC, diğer Wayland oturumları | Önce yüzey ve konum kaynaklarını ayrı ayrı dene. | Yalnızca üst katman varsa takip vaat etme. Önizleme veya destekleyen ortamlarda isteğe bağlı [Xcursor teması](https://man.archlinux.org/man/Xcursor.3.en) sunulabilir. Tema kareleri zamanla değişir, etkileşim mantığını çalıştırmaz. |

### Ortak çözümün sınırları

- [Wayland protokolünde](https://wayland.freedesktop.org/docs/html/apa.html) olağan işaretçi hareketi odaklı yüzeye göre bildirilir. Başka bir uygulamanın üzerindeyken sıradan bir istemci işaretçiyi serbestçe değiştiremez. [Layer Shell](https://wayland.app/protocols/wlr-layer-shell-unstable-v1) çizim katmanını sağlar. Boş giriş bölgesi sayesinde alttaki uygulama fareyi alır, Pawser da konum için ayrı kaynağa ihtiyaç duyar.
- [XWayland](https://wayland.freedesktop.org/docs/book/Xwayland.html) bir uyumluluk katmanıdır. Sadece `DISPLAY` değişkenine veya X11 bağlantısının açılmasına bakarak genel takip desteği ilan etmeyelim.
- [InputCapture](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.InputCapture.html) etkinleştirmeyi compositor’a bırakır. Uygulama istediği anda pasif dinlemeyi başlatamaz. [ScreenCast](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.ScreenCast.html) bazı ortamlarda konumu PipeWire üst verisiyle sunabilir. Sürekli ekran paylaşımı iznini bir masaüstü karakteri için varsayılan bağımlılık yapmayalım.
- [Linux giriş aygıtı olayları](https://docs.kernel.org/6.16/input/event-codes.html) fiziksel hareketi bildirebilir. Hızlandırma, ekran dönüşümleri ve imlecin yazılımla taşınması yüzünden bu hareketleri toplamak güvenilir masaüstü koordinatı vermez. Root, `input` grubu veya klavye kaydı gerektirmeyen kurulum hedefleyelim.

## Önerilen mimari

1. **Davranış motoru.** Rust ile pencere sisteminden bağımsız bir kütüphane iyi bir başlangıç. Zaman damgalı konum, düğme, kaydırma, ekran düzeni ve duraklatma olaylarını işlesin. Çıktısı karakterin pozu, yönü, konumu ve sonraki güncelleme zamanı olsun. Aynı kayıtlı test hareketi Linux, Windows, macOS ve isteğe bağlı WebAssembly önizlemesinde karşılaştırılabilir.
2. **Çizim.** İlk sürümde özgün bir karakter, yönlere ayrılmış kareler ve süreleri içeren bir veri dosyası yeterli. Tıklama noktası anında güncellenir. Gövde esneyerek izler, hız arttıkça adım sıklığı artar. Ekran kenarında karakterin tarafı değişir. Temalar yalnızca veri ve görsel içersin. İleride iskelet animasyonu eklenebilir.
3. **Masaüstü bağlantıları.** Konum, düğme, kaydırma, çizim ve işaretçiyi gizleme desteğini ayrı ayrı sorgula. KWin içinde ağır çizim veya bekleyen IPC çalıştırma. Hareketleri bir sonraki kareye kadar birleştir, basma ve bırakma sırasını koru. Kilit ekranında veri iletimini kes, bağlantı koptuğunda karakteri gizle. GNOME’da çizimi GJS tarafında tut. [Eklenti inceleme kuralları](https://gjs.guide/extensions/review-guidelines/review-guidelines.html) nedeniyle Rust ikilisini eklentiye gömmek yerine ayrı dağıt veya temel hareketi GJS içinde çalıştır.
4. **Kaynak kullanımı.** Ekran düzenini mantıksal koordinatlarda tut. Her çıkışın ölçeğini ve dönüşünü çizim sırasında uygula. Yalnızca eski ve yeni karakter alanını güncelle. Hareketsizken sürekli 60 FPS çizme. Tam ekran oyunlarda duraklatma, ekran paylaşımı öncesi hızlı kapatma ve azaltılmış hareket seçeneği sun.
5. **Dağıtım.** Ortak uygulamayla masaüstü eklentilerini ayrı sürümle. Önce CachyOS/Arch üzerinde KWin sürümüne bağlı paket, ardından Fedora ve Ubuntu üzerinde kurulum testleri. AppImage ana programı taşıyabilir. [Flatpak izinleri](https://docs.flatpak.org/en/latest/sandbox-permissions.html) ve ana sistemde çalışan eklentiler ayrıca tasarlanmalı. Bir paketin açılması tüm özelliklerin çalıştığı anlamına gelmez.

## Sanal makineler ve diğer işletim sistemleri

**Sanal makinelerde** Pawser’ı misafir işletim sisteminde çalıştırmak en tutarlı seçenek. Misafirin aldığı olayları ve kendi koordinatlarını kullanır. Ana makinede çalışan Pawser misafirin içinde olanları güvenilir biçimde ayırt edemez. [VirtualBox fare entegrasyonu](https://docs.oracle.com/en/virtualization/virtualbox/7.2/user/guestadditions.html) ve [SPICE](https://www.spice-space.org/spice-user-manual.html) gibi çözümlerde görünen işaretçi ile misafirin çizdiği karakter farklı zamanlarda güncellenebilir. Yakalama açık ve kapalıyken, pencere ölçeklendiğinde, tam ekrana geçerken ve işaretçi dışarı çıktığında sınama gerekir. **Pencere yöneticileri (WM) açısından** X11’de geniş uyum hedeflenebilir. Wayland’da görüntü sunucusu ve pencere yönetimi aynı compositor içinde birleştiği için yukarıdaki matris geçerli.

**Windows.** [GetCursorPos](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getcursorpos), fareye özel [Raw Input](https://learn.microsoft.com/en-us/windows/win32/inputdev/about-raw-input) ve tıklamayı geçiren [katmanlı pencere](https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features) kullanılabilir. Farklı DPI değerleri, negatif koordinatlar, güvenli masaüstüne geçiş ve tam ekran oyunlar test kapsamına girmeli.

**macOS.** [NSEvent.mouseLocation](https://developer.apple.com/documentation/AppKit/NSEvent/mouseLocation), [yerel ve genel olay izleyicileri](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/EventOverview/MonitoringEvents/MonitoringEvents.html) ve [NSWindow.ignoresMouseEvents](https://developer.apple.com/documentation/appkit/nswindow/ignoresmouseevents) uygun başlangıç noktaları. Spaces, tam ekran geçişi, Retina ölçeği ve izinler gerçek cihazda sınanmalı. İki platformda da işaretçiyi sistem genelinde değiştirmek ve ekran kaydından dışlamak ayrı kabul testleri gerektirir.

## Geliştirme sırası ve kabul ölçütleri

1. **KDE Wayland üzerinde ilk çalışan sürüm.** Yerel iki ekran arasında özgün bir karakter yürüsün, hızlanıp dursun, uyusun. Sistem işaretçisi her zaman görünür kalsın. Metin seçme, sürükleme ve kaydırma Pawser açıkken aynen çalışsın.
2. **İkinci entegrasyon olarak gerçek Xorg.** Ortak motoru doğrula. KDE’de isteğe bağlı C++ eklentisiyle ve X11’de XI2 ile pati, tutunma ve yuvarlanmayı ekle. Eklenti yokken yalnızca takip çalışsın.
3. **GNOME ve dağıtım testleri.** En az iki GNOME Shell sürümü, birden fazla dağıtım, %100 ve %150 ölçekli karışık ekranlar, ekran çıkarma, kilit ve uyku dönüşü. KWin güncellemesi sonrasında eski eklentinin devreden çıkması ayrıca sınansın.
4. **Desteği genişletme.** Hyprland, Sway ve niri için özellikleri tek tek doğrula. KVM/QEMU + SPICE ile VirtualBox misafirlerini gerçek donanım sonuçlarından ayrı kaydet. Windows ve macOS bağlantıları aynı olay örneklerini kullanabilsin.

Yayın öncesi her ortamda boşta işlemci tüketimi, bellek, hareketten ilk görünür kareye gecikme ve kaçırılan tıklamalar ölçülmeli. Destek beyanı test edilen sürüm ve özelliklerle sınırlı tutulmalı.
