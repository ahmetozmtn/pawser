# Pawser

Pawser, masaüstünde fare işaretçisinin yanında dolaşan küçük bir hayvan arkadaşı. İlk karakter Mochi, fareyi hareket ettirdiğinizde peşinizden koşar, durduğunuzda kıvrılıp uyur. Sistem işaretçisi görünür kalır ve tıklamalar her zamanki gibi alttaki uygulamaya gider.

![Mochi yürürken, pati atarken ve uyurken. Alt sırada Luna, Biscuit ve Mallow.](docs/concepts/pawser-pets-v1.png)

**Proje aşaması** — M1 (KDE Wayland üzerinde çalışan Mochi) tamamlandı ve M2 `dev` dalında geliştiriliyor. Taşınabilir davranış çekirdeği (`pawser-core`), Türkçe ve İngilizce mesajlar ile React dil seçicisi bağımsız olarak çalışıyor. Mochi'nin on klibi (altı temel + dört etkileşimli: `swat`, `hold`, `roll`, `dizzy`) sentetik olaylarla yerel olarak oynatılabiliyor. KDE Wayland'da Mochi, KWin'den aldığı konumu izleyerek farklı ölçekli çıkışlarda uygulamaların üstünde görünebiliyor; komut satırı denetimi ve ekran kilidi izole KWin oturumlarında doğrulandı. Ortak X11 adaptörü eklendi ancak yerel KDE X11 ve GNOME X11 oturumlarında canlı doğrulama henüz yapılmadı. GNOME Wayland ve ayarlar penceresi henüz hazır değil.

## KDE Wayland'da Mochi'yi çalıştırma

Linux'ta çalışma alanını derlemek için Rust, pkg-config ve libdbus-1 geliştirme dosyaları gerekir. KDE Plasma Wayland oturumunda proje kökünden başlat.

```sh
cargo run --locked --release -p pawser-daemon
```

Pawser bu terminalde çalışır. KWin'e yüklenen geçici betik işaretçi konumunu yerel sürece iletir. Koordinatlar uygulama günlüğüne yazılmaz. Mochi işaretçinin bulunduğu ekranda 64 × 64 mantıksal piksellik saydam bir alanda görünür. Solda yer kalmazsa sağa geçer. Ekran belirlenemezse uygun konum gelene kadar gizlenir.

### İkinci terminalden denetleme

Proje kökünde istediğin komutu çalıştır. Aşağıdaki örnekler varsayılan Cargo çıktı dizinini kullanır.

| Komut | Etki |
|---|---|
| `target/release/pawser-daemon status` | Konum paylaşmadan takip, bekleme, duraklatma veya kilit durumunu bildirir. |
| `target/release/pawser-daemon pause` | Mochi'yi gizler ve KWin konum betiğini kaldırır. |
| `target/release/pawser-daemon resume` | Elle duraklatmayı kaldırır. Ekran kilitliyse açılmasını bekler. |
| `target/release/pawser-daemon quit` | Yüzeyi ve betiği kaldırıp süreci kapatır. İlk terminalde `Ctrl+C` de kullanılabilir. |

Ekran kilitlenince takip durur. Kilit açılınca elle duraklatma korunur. Takip yeniden etkinleştiğinde Mochi yeni konumu bekler. Duraklatma tercihi süreç kapatılana kadar geçerlidir. Kilit durumu doğrulanamazsa, Layer Shell açılamazsa veya KWin bağlantısı kaybolursa süreç çıkar. Bağlantı düzelince yeniden başlat. Yerel X11 oturumunda aynı ikili ortak `x11rb` adaptörünü seçer; saydamlık (32 bit ARGB ve etkin birleştirici) veya boş XShape giriş bölgesi doğrulanamazsa çizim yapmaz. Yerel KDE X11 ve GNOME X11 oturumları henüz canlı olarak sınanmadı. GNOME Wayland bağlantısı henüz hazır değil.

### İzole KWin testleri

[Deneme betiği](tools/test-kwin.sh) geçici bir kullanıcı dizini, ayrı bir D-Bus oturumu ve sanal KWin kullanır. Kilit ve kilit açma olaylarını [test servisi](tools/lock-fixture.py) üretir. Bash, KWin 6, dbus-run-session, busctl, gdbus, mountpoint, awk, Python 3, dbus-python ve PyGObject gerekir. İkinci komut Plasma başlatıcısını, üçüncü komut kscreen-doctor ile iki sanal çıkışı sınar.

```sh
bash tools/test-kwin.sh
WRAPPED=1 bash tools/test-kwin.sh
MULTI=1 bash tools/test-kwin.sh
bash tools/test-x11-guard.sh
```

[X11 XWayland koruma betiği](tools/test-x11-guard.sh) izole `kwin_wayland --xwayland` oturumunda X11 adaptörünün XWayland'ı reddettiğini sınar; bu test yerel X11 oturum doğrulaması yerine geçmez. [Kaynak kullanımı ve gecikme ölçümleri](docs/PERFORMANCE.md) için ayrı bir sanal oturum kullanılır.

## Mochi'nin hareketlerini izleme

Proje kökünde [yerel çizim örneğini](crates/pawser-renderer/examples/replay.rs) çalıştır. Grafik oturumu gerekmez.

```sh
cargo run --release --locked -p pawser-renderer --example replay
```

Oluşan `target/mochi-replay.png` dosyasını hareketli PNG (APNG) destekleyen bir görüntüleyicide aç. Sekiz saniyelik döngüde Mochi yürür, hızlanır, durur, dinlenir, uyur ve işaretçi geri dönünce uyanır. Örnek yalnızca sentetik konumlar kullanır. Masaüstünde pencere açmaz, gerçek fareyi izlemez. Dinlenme ve uyku eşikleri örnekte 700 ve 1500 ms'ye kısaltıldı. Çekirdeğin varsayılanları 3 ve 15 saniyedir.

[Çizim testleri](crates/pawser-renderer/tests/replay.rs) için `cargo test --locked -p pawser-renderer` çalıştır.

## Mochi paketini doğrulama

[Karakter paketindeki](assets/pets/mochi/README.md) klipleri ve saydam kareleri grafik oturumu olmadan kontrol etmek için proje kökünde çalıştır.

```sh
cargo run --locked -p pawser-animation --example check_pet
cargo test --locked -p pawser-animation
```

Doğrulayıcı başarı durumunda sessizce çıkar. Varsayılan olarak sistem dilini kullanır. Başka bir paket dizini ve dil seçmek için komutun sonuna `-- assets/pets/mochi tr` veya `-- assets/pets/mochi en` ekle.

## Davranış çekirdeğini test etme

`pawser-core` testleri sahte saat ve sentetik konum olayları kullanır. Grafik oturumu gerekmez. Testleri proje kökünde şu komutla çalıştır.

```sh
cargo test --locked -p pawser-core
```

## Dil desteğini deneme

Varsayılan seçim sistem dilidir. Desteklenmeyen bir dilde veya eksik çeviride İngilizce kullanılır. Rust ve Cargo ile proje kökünde örnek bir durum mesajını deneyebilirsin.

```sh
cargo run --locked -p pawser-i18n --example status
cargo run --locked -p pawser-i18n --example status -- tr
cargo run --locked -p pawser-i18n --example status -- en
```

Rust testleri ile React bileşeninin tür kontrolü ve testleri için aşağıdaki komutları çalıştır. React tarafında Node.js ve npm gerekir.

```sh
cargo test --workspace --locked
npm --prefix apps/settings ci --ignore-scripts
npm --prefix apps/settings run typecheck
npm --prefix apps/settings test
```

Yeni bir dil eklemek için [çeviri rehberine](locales/README.md) bak.

## Lisans

Pawser'ın kaynak kodu [MIT Lisansı](LICENSE) ile sunulur. Karakter çizimlerinin ve seslerin kullanım koşulları ayrıca belirlenecek.

## İlk hedef

KDE Plasma Wayland oturumunda Mochi iki ekran arasında işaretçiyi takip edebilmeli. Kullanıcı metin seçerken, dosya sürüklerken veya sayfayı kaydırırken hiçbir giriş kaybolmamalı. İlk işler [BACKLOGS.md](BACKLOGS.md) içindeki M1 bölümünde.

Linux kapsamı KDE Plasma ve GNOME'un X11 ve Wayland oturumlarıyla sınırlı. Yalnızca sınanan sürümler için destek beyan edilecek. Ortak çekirdeği Windows ve macOS'a taşınabilir tutuyoruz.

## Proje belgeleri

| Aradığım bilgi | Belge |
|---|---|
| Kullanıcı deneyimi, kapsam ve başarı ölçütleri | [Ürün gereksinimleri](PRD.md) |
| Hangi işi hangi sırada yapacağız? | [İş listesi ve kilometre taşları](BACKLOGS.md) |
| Neden bu teknik yaklaşımı seçtik? | [Mimari karar kayıtları](ADR.md) |
| Girdi, davranış motoru ve çizim nasıl bağlanacak? | [Mimari](docs/ARCHITECTURE.md) |
| Karakterler nasıl görünecek ve hareket edecek? | [Karakter tasarım rehberi](docs/DESIGN.md) |
| Bir özelliği veya oturumu nasıl doğrularız? | [Test ve yayın planı](docs/TESTING.md) |
| Kaynak kullanımı ve gecikme ölçümleri neler? | [Performans ölçümleri](docs/PERFORMANCE.md) |
| Commit, push, PR ve issue kuralları neler? | [Katkı rehberi](CONTRIBUTING.md) |
| Projede çalışan ajanlar hangi kuralları izleyecek? | [Çalışma yönergeleri](AGENTS.md) |
| KWin deneyinde ne gözlendi? | [İlk fizibilite araştırması](docs/fizibilite.md) |
| Pawser adını başka hangi ürünler kullanıyor? | [İsim ve marka ön araştırması](docs/isim-arastirmasi.md) |
