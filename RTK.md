# RTK kullanımı

Proje komutlarında RTK kuruluysa desteklediği komutları doğrudan kullan. Otomatik komut yönlendirmesinin açık olduğunu varsayma.

- Kurulumu `rtk --version` ile kontrol et.
- Dizinleri `rtk ls -la` ile incele. Git deposu varsa `rtk git status --short` ve `rtk git diff` kullan.
- Komutun ham çıktısı gerekiyorsa veya özel bir RTK alt komutu yoksa `rtk proxy <komut> [argümanlar]` kullan.
- RTK istatistikleri için `rtk gain` ve `rtk gain --history`, komut analizi için `rtk discover` doğrudan çağrılır.

RTK bulunmayan ortamlarda aynı geliştirme ve test komutları doğrudan çalıştırılabilir. RTK, Pawser'ın çalışma zamanı bağımlılığı değildir.
