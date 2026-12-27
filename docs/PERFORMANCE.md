# Pawser kaynak kullanımı ve gecikme ölçümleri

Bu belge [test planındaki](TESTING.md) T10 yöntemine göre izole sanal KWin oturumunda alınan ilk ölçümleri kaydeder. Sonuçlar fiziksel monitör veya gerçek masaüstü oturumu kanıtı yerine geçmez.

## Ortam

| Alan | Değer |
|---|---|
| Tarih | 2026-12-27 |
| İş kimliği | PW-007 · T10 |
| Dağıtım ve çekirdek | CachyOS rolling · Linux `7.3.0-4-cachyos` (`x86_64`) |
| Donanım | Intel Core i5-6200U @ 2.30 GHz (4 mantıksal çekirdek), 15 GiB RAM |
| Güç profili | `performance` (`powerprofilesctl`), CPU ölçekleme: `powersave` |
| Masaüstü ve compositor | KWin `6.8.1`, izole sanal çıkış (`kwin_wayland --virtual --no-lockscreen --width 800 --height 600`) |
| Ekran ve ölçek | 800 × 600, %100 ölçek, fiziksel panel yok (sentetik girdi 60 Hz · 16,67 ms aralık) |
| Derleme | `cargo build --locked --release -p pawser-daemon` (`rustc 1.99.1`), ayarlar penceresi kapalı |

## Yöntem

Ölçümler [ölçüm betiği](../tools/benchmark/run.sh), [örnekleyici](../tools/benchmark/measure.py) ve [sentetik hareket üreticisi](../tools/benchmark/motion.cpp) ile izole bir `dbus-run-session` içinde çalıştırıldı.

```sh
bash tools/benchmark/run.sh baseline
bash tools/benchmark/run.sh pawser
bash tools/benchmark/run.sh trace
```

- `baseline` ve `pawser` modları 3 kez tekrarlandı. Her tekrarda 30 saniye ısınma, ardından 60 saniye hareketsiz ve 60 saniye 60 Hz sentetik yatay hareket (3600 örnek) ölçüldü.
- CPU değerleri bir mantıksal çekirdek %100 olacak şekilde `/proc/<pid>/stat` üzerinden tüm iş parçacıkları dahil hesaplandı.
- `pawser-daemon` belleği `/proc/<pid>/smaps_rollup` üzerinden tepe PSS olarak okundu. Linux izin kısıtı nedeniyle `kwin_wayland` için `smaps_rollup` okunamadığından `/proc/<pid>/status` üzerinden tepe `VmRSS` ayrı raporlandı.
- `trace` modu ayrı bir çalıştırmada `WAYLAND_DEBUG=1` ile yalnızca yazılım zaman damgalarını topladı. Sonuç, **olaydan çizim gönderimine kadar ölçülen süre** olarak etiketlendi; ekranda görülme süresini kanıtlamaz.

## CPU ve bellek (3 tekrar)

| Süreç ve durum | CPU medyan | CPU en kötü | Bellek medyan | Bellek en kötü | Metrik |
|---|---:|---:|---:|---:|---|
| `pawser-daemon` · boşta | %0,17 | %0,18 | 5,77 MiB | 5,78 MiB | PSS |
| `pawser-daemon` · hareketli | %2,70 | %2,70 | 5,77 MiB | 5,78 MiB | PSS |
| `kwin_wayland` · boşta (Pawser kapalı) | %0,27 | %0,27 | 285,25 MiB | 285,25 MiB | VmRSS |
| `kwin_wayland` · boşta (Pawser açık) | %0,43 | %0,47 | 292,74 MiB | 293,00 MiB | VmRSS |
| `kwin_wayland` · hareketli (Pawser kapalı) | %4,27 | %4,45 | 285,25 MiB | 285,25 MiB | VmRSS |
| `kwin_wayland` · hareketli (Pawser açık) | %7,70 | %8,08 | 293,55 MiB | 293,96 MiB | VmRSS |

### KWin ek maliyeti (Pawser açık − kapalı)

| Durum | KWin CPU ek maliyeti (medyan / en kötü) | KWin VmRSS farkı (medyan) |
|---|---|---|
| Boşta | +%0,17 / +%0,20 | +7,50 MiB |
| Hareketli (60 Hz) | +%3,43 / +%3,63 | +8,30 MiB |

## Olaydan çizim gönderimine kadar ölçülen süre

| Metrik | Sonuç |
|---|---|
| Sentetik hareket örneği | 3600 (60 saniye, 60 Hz) |
| Eşleşen Wayland `commit` sayısı | 3530 (%98,1 · ~58,8 kare/sn) |
| Gecikme p50 (medyan) | 0,51 ms |
| Gecikme p95 | 4,01 ms |
| Referans örnekleme aralığı | 16,67 ms (60 Hz; fiziksel panel yok) |

## PRD hedefleriyle karşılaştırma

[PRD](../PRD.md) hedefleriyle karşılaştırma:

- **Boşta CPU (<%0,5):** `pawser-daemon` %0,17 medyan / %0,18 en kötü ile hedef içinde. KWin ek maliyeti +%0,17 medyan.
- **Hareketli CPU (<%3):** `pawser-daemon` %2,70 medyan / %2,70 en kötü ile tek başına hedef içinde. Ancak **hedef aşımı / dikkat noktası:** 60 Hz yoğun harekette `kwin_wayland` tarafında +%3,43 medyan (+%3,63 en kötü) ek CPU maliyeti gözlendi. Bu ek yük KWin betiği ile D-Bus üzerinden saniyede ~60 çağrı ve katman konum güncellemesinden kaynaklanıyor; ileride olay taşıma ve çizim iyileştirmelerinde (ADR-004, PW-011) yeniden değerlendirilecek.
- **Arka plan belleği (<50 MB):** `pawser-daemon` tepe 5,78 MiB PSS ile hedef içinde.
- **Kare hızı (60 FPS) ve ilk görünür tepki (<16 ms):** Yazılım zaman damgalarıyla 3530/3600 hareket çizim gönderimiyle eşleşti (p50 0,51 ms, p95 4,01 ms). Fiziksel panel üzerinde sunulan kareler ve girdi-ekran gecikmesi ölçülmedi.

## Ölçülemeyen ve açık kalanlar

- Fiziksel monitörde gerçek panel yenileme hızı ve fiziksel girdi ile ekran değişimi arasındaki uçtan uca gecikme ölçülmedi.
- `kwin_wayland` sürecinin gerçek PSS değeri okunamadığı için `VmRSS` kullanıldı; paylaşımlı kütüphane payı ayrıştırılmadı.
- Fiziksel çift monitörde, yüksek Hz panellerde ve gerçek Plasma oturum kilidi ile askıdan dönüşte ölçüm alınmadı.
