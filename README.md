# Pawser

Pawser, masaüstünde fare işaretçisinin yanında dolaşan küçük bir hayvan arkadaşı. İlk karakter Mochi, fareyi hareket ettirdiğinizde peşinizden koşar, durduğunuzda kıvrılıp uyur. Sistem işaretçisi görünür kalır ve tıklamalar her zamanki gibi alttaki uygulamaya gider.

![Mochi yürürken, pati atarken ve uyurken. Alt sırada Luna, Biscuit ve Mallow.](docs/concepts/pawser-pets-v1.png)

**Proje aşaması** — Taşınabilir davranış çekirdeği (`pawser-core`), Türkçe ve İngilizce mesajlar ile React dil seçicisi bağımsız olarak çalışıyor. Mochi'nin altı klibi sentetik işaretçi hareketleriyle yerel olarak oynatılabiliyor. KDE Wayland'da Mochi, KWin'den aldığı konumu izleyerek uygulamaların üstünde görünebiliyor. Farklı ölçeklerde iki sanal çıkış arasında takip sınandı. Ayarlar penceresi henüz hazır değil.

## KDE Wayland'da Mochi'yi çalıştırma

Linux'ta çalışma alanının tamamını derlemek için Rust, pkg-config ve libdbus-1 geliştirme dosyaları gerekir. [İzole test](tools/test-kwin.sh) ayrıca Bash, KWin 6, dbus-run-session, busctl, mountpoint ve awk kullanır. Aşağıdaki komutlar geçici bir kullanıcı veri dizini, ayrı bir D-Bus oturumu ve sanal KWin açar. İkinci komut Plasma'nın başlatıcı sürecini, üçüncü komut iki sanal çıkışta ölçek ve ekran değişimlerini sınar. Üçüncü komut için kscreen-doctor gerekir.

```sh
bash tools/test-kwin.sh
WRAPPED=1 bash tools/test-kwin.sh
MULTI=1 bash tools/test-kwin.sh
```

Kendi **KDE Plasma Wayland** oturumunda Mochi'yi denemek istersen aşağıdaki komut KWin'e geçici bir betik yükler. Bu geliştirme sürümünü kaynak dizininden çalıştır. Betik işaretçi konumunu yerel sürece iletir. Koordinatlar günlüğe yazılmaz. Mochi işaretçinin bulunduğu ekranda 64 × 64 mantıksal piksellik saydam bir alanda görünür. Solda yer kalmazsa sağa geçer. Üst ve alt kenarlarda ekran içinde kalır. İşaretçinin ekranı belirlenemezse uygun konum gelene kadar gizlenir. Kilit ekranında otomatik duraklatma eklenene kadar denemeyi ekranı kilitlemeden önce `Ctrl+C` ile bitir.

```sh
cargo run --locked -p pawser-daemon
```

Normal kapanışta yüzey ve betik kaldırılır. Layer Shell açılamazsa çizim başlamaz. Bağlantı kaybolursa süreç eski konumu temizleyip çıkar. KWin hazır olunca komutu yeniden çalıştır. X11, GNOME ve doğrulanamayan oturumlarda süreç nedeni bildirip takip başlatmadan çıkar.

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
| Commit, push, PR ve issue kuralları neler? | [Katkı rehberi](CONTRIBUTING.md) |
| Projede çalışan ajanlar hangi kuralları izleyecek? | [Çalışma yönergeleri](AGENTS.md) |
| KWin deneyinde ne gözlendi? | [İlk fizibilite araştırması](docs/fizibilite.md) |
| Pawser adını başka hangi ürünler kullanıyor? | [İsim ve marka ön araştırması](docs/isim-arastirmasi.md) |
