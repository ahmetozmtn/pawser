# Pawser çeviri rehberi

Her dilin iki dosyası var. Rust durum mesajlarını [app.ftl](en/app.ftl) içinden, React ayarlar metinlerini [settings.json](en/settings.json) içinden okur. Aynı cümleyi iki yerde tutmak gerekmez.

## Dil nasıl seçilir?

- `system` işletim sisteminin dilini izler. Rust tarafında `Localizer::new("system")` sistem dilini okur. React tarafında `LanguageProvider` dışarıdan verilen `systemLocale` değerini, verilmediyse `navigator.language` değerini kullanır.
- `tr` veya `en` seçimi sistem dilinden önceliklidir. `tr_TR.UTF-8` ile `tr-TR` aynı kataloğu kullanır. Desteklenmeyen bir dilde İngilizce seçilir.
- Bir çeviri eksikse yalnızca o metin İngilizceye döner. Anahtar İngilizcede de yoksa anahtar görünür. Yeni metnin İngilizce karşılığını daima ekle.

## Yeni çeviri ekleme

1. [İngilizce katalogları](en/) yeni dilin küçük harfli koduyla açtığın dizine kopyala. [Türkçe örneğine](tr/) bakabilirsin.
2. Anahtarları, Fluent değişkenlerini ve ürün adlarını koru. Örneğin `status-running` mesajında `{ $pet }` karakter adıdır. `nativeName` değerine dilin kendi dilindeki adını yaz.
3. [Rust dil listesine](../crates/pawser-i18n/src/lib.rs) yeni FTL kaynağını, [React kaynaklarına](../apps/settings/src/i18n.tsx) yeni JSON dosyasını ekle. Dil seçicisi seçenekleri bu listeden üretir.
4. [Test komutlarını](../README.md) çalıştır. Yeni dil için örnek bir bölge kodunu, elle seçimi ve eksik çeviriyi dene. Sağdan sola yazılan dillerde belge yönünü ve yerleşimi gerçek arayüzde de kontrol et.

## React bağlantısı

Dil tercihini üst bileşen yönetir. Aşağıdaki örnekte `preference` ve `setPreference` aynı durumu kullanır.

```tsx
<LanguageProvider preference={preference} systemLocale={systemLocale}>
  <LanguagePicker preference={preference} onChange={setPreference} />
</LanguageProvider>
```

Sağlayıcı belgeye `lang` ve `dir` değerlerini uygular. Seçici kendi başına diske yazmaz. Kalıcı tercih ve Rust süreciyle eşitleme [PW-014](../BACKLOGS.md) kapsamındadır.
