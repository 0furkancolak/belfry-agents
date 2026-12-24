# belfry-agents

Bilgisayarda açık olan Claude Code ve Codex süreçlerini tek tabloda gösterir: bellek, CPU, çalışma süresi, token toplamları ve son hareket. Yalnızca okur. Mesaj içeriğini göstermez ve saklamaz, oturumları durdurmaz.

![belfry-agents penceresi, açık tema, uydurma verilerle](docs/ekran.png)

![belfry-agents penceresi, koyu tema, uydurma verilerle](docs/ekran-koyu.png)

## Çalıştırma

Rust 1.95 veya üstü gerekir. Pencere Rust 1.101 ile denendi, daha eski sürümler yetmeyebilir.

```sh
cargo run --release                             # canlı terminal ekranı, q ile çıkılır
cargo run --release -- --once                   # tabloyu bir kez yazar
cargo run --release -- --by-folder              # her klasör için bir satır yazar
cargo run --release -- --json                   # başka programlar için JSON yazar
cargo run --release --features gui -- --gui     # pencereyi açar
```

Pencere, varsayılanda kapalı olan `gui` özelliğiyle derlenir. Kurmak için `cargo install --path . --locked --features gui` kullanılabilir. Debian ve Ubuntu'da şu paketler gerekir: `libvulkan1 mesa-vulkan-drivers libfontconfig1-dev libxkbcommon-x11-dev libwayland-dev`.

Örnek çıktı (yollar ve sayılar uydurmadır):

```text
AGENT   PID   MEMORY    CPU  RUNNING    INPUT   CACHED   OUTPUT  SUBAGENTS  LAST ACTIVITY  SESSION    FOLDER
claude  372  612 MiB  12.3%   2h 05m   102.1k     1.2M    57.6k     138.2k         4s ago  exact      ~/projeler/site
claude  990  301 MiB   0.0%   3d 04h  unknown  unknown  unknown    unknown        unknown  unknown    ~/projeler/api
codex   981  148 MiB   0.4%  16m 40s    2.0k?    3.0k?     654?    unknown    1m 10s ago?  by folder  ~/projeler/api

Total 1.0 GiB of 16.0 GiB (6.5%)
```

| Seçenek | Anlamı |
| --- | --- |
| `--once` | Tabloyu bir kez yazar ve çıkar. Çıktı terminal değilse bu kip kendiliğinden seçilir. |
| `--by-folder` | Aynı klasörde çalışan ajanları toplar ve bir kez yazar. `KNOWN` sütunu, token toplamının kaç ajanı içerdiğini gösterir. |
| `--json` | Ajanları ve klasör toplamlarını bir kez JSON olarak yazar. Bilinmeyen değerler `null` olur. |
| `--gui` | Pencereyi açar. |
| `--interval <SANİYE>` | Canlı ekranın ve pencerenin yenilenme aralığı, 1 ile 3600 arası. Varsayılan 2. |
| `--warn-percent <N>` | Toplam bellek fiziksel belleğin yüzde N'ine ulaşınca uyarır, 1 ile 100 arası. Varsayılan 50. |

Değerler `--interval=3` biçiminde de yazılabilir.

**Canlı ekran.** Yukarı ve aşağı oklarla veya `k` ve `j` ile satır seçilir. Sıralama değişse de seçim aynı süreçte kalır, süreç biterse yakındaki satıra geçer. `q`, `Esc` veya `Ctrl+C` ile çıkılır. Dar terminalde sığmayan sütunlar gizlenir ve kaç sütunun gizlendiği alt satırda yazar; sayılar yarım gösterilmez. Uzun klasör adları `…` ile kısaltılır.

**Pencere.** Üstteki kartlar toplam belleği, ajan sayısını, CPU'yu ve token toplamını gösterir. Bellek çubuğundaki çizgi uyarı eşiğidir. Listede bir sütun başlığına tıklanınca sıralama değişir, yeniden tıklanınca tersine döner. Seçili ajanın CPU ve bellek grafikleri ile token dağılımı ayrıntı panelindedir. Arama; program adına, klasöre ve süreç numarasına bakar, kartlar her zaman bütün ajanları toplar.

Pencere daralınca ayrıntı paneli listenin altına iner, küçük pencerede gizlenir. Sığmayan sütunlar da gizlenir; `Input`, `Cached`, `Output`, `Subagents`, `PID` ve `Session` sütunları yalnızca geniş pencerede görünür. Kısaltılan klasör yolunun tamamı, imleç üzerinde beklerken okunabilir.

| Tuş | İşi |
| --- | --- |
| Yukarı, Aşağı veya `k`, `j` | Ajan seçer |
| Sol, Sağ | Sıralanan sütunu değiştirir |
| `R` | Sırayı ters çevirir |
| `G` | Klasöre göre gruplar |
| `T` | Temayı değiştirir: sistem, açık, koyu |
| `/` veya `Cmd+F`, `Ctrl+F` | Aramaya geçer. `Enter` listeye döner, `Esc` aramayı temizler. |
| `Tab`, `Enter` | Düğmeler ve sütun başlıkları arasında gezer, seçer |
| `Cmd+Q` veya `Ctrl+Q` | Çıkar. Pencere kapanınca da program biter. |

## Nasıl çalışır

**Süreçler.** Süreç listesi `sysinfo` ile okunur. `claude` veya `codex` adıyla başlatılan programlar ve `node` ile çalışan sürümleri listelenir. Kabuk sarmalayıcıları ve başlatıcılar ayrı satır olmaz, başlattıkları ajanın satırına eklenir. Komut satırında istem metni bulunabileceği için argümanlar yalnızca programı tanımakta kullanılır, ekrana yazılmaz.

**Bellek ve CPU.** Her satır, alt süreçlerin tamamını da içerir. CPU'da yüzde 100 bir tam çekirdektir. Bir ajan başka bir ajanın içinde çalışıyorsa ikisinin de satırı vardır, ama toplamda her süreç bir kez sayılır.

**Token'lar.** `INPUT` önbellekten gelmeyen girdi (önbelleğe yazılan kısım dahil), `CACHED` önbellekten okunan girdi, `OUTPUT` çıktıdır.
- Claude Code: `$CLAUDE_CONFIG_DIR/projects/*/*.jsonl` (varsayılan `~/.claude`). Aynı yanıt birkaç satırda tekrarlandığı için mesaj kimliğine göre bir kez sayılır.
- Claude alt ajanları: `<oturum>/subagents/` altındaki dosyalar. Payları `SUBAGENTS` sütununda ayrıca görünür ve oturumun toplamına dahildir. Birden fazla dosyada geçen yanıt bir kez sayılır.
- Codex: `$CODEX_HOME/sessions` (varsayılan `~/.codex`). Dosyadaki son birikimli toplam alınır.

Dosyalar artımlı okunur: her yenilemede yalnızca eklenen satırlara bakılır. Dosya kısalır, yerine başkası konur veya içeriği yeniden yazılırsa baştan okunur. Tanınmayan satırlar ve 16 MiB'den uzun satırlar atlanır.

**Arayüzler.** Terminal ekranı, düz çıktı, JSON ve pencere aynı ölçümü kullanır. Canlı ekranda ve pencerede ölçüm ayrı bir iş parçacığında yapılır, bu yüzden büyük dosyalar okunurken arayüz donmaz. Pencere her süreç için en çok 600 ölçüm saklar ve biten süreçleri unutur.

**Süreç ile oturumun eşleşmesi.** `SESSION` sütunu eşleşmenin ne kadar kesin olduğunu gösterir:
- `exact`: Claude Code'un kendi süreç kaydı (`~/.claude/sessions/<pid>.json`) oturumu adıyla belirtiyor.
- `by folder`: Kayıt yok. Klasörde tek süreç var ve süreç başladıktan sonra değişen tek oturum dosyası bu. Bu bir tahmindir; dar ekranda `SESSION` sütunu gizlense de belli olsun diye değerlerin sonuna `?` konur.
- `unknown`: Eşleşme bulunamadı veya birden fazla aday var. Tahmin yapılmaz, token ve son hareket de `unknown` olur.

## Sınırlar

- **macOS'ta denenmedi.** Terminal sürümü `aarch64-apple-darwin` hedefi için `cargo clippy` kontrolünden geçti, ama bir Mac'te bağlanmadı ve çalıştırılmadı. Pencerenin macOS derlemesi hiç denetlenmedi.
- **Gerçek Codex ile denenmedi.** Codex okuyucusu, herkese açık anlatımlardaki biçime göre yazıldı ve uydurma dosyalarla test edildi. Claude Code tarafı Linux'ta çalışan gerçek bir süreçle denendi.
- Oturum dosyalarının ve süreç kaydının biçimi belgelenmemiştir. Biçim değişirse değerler `unknown` olabilir veya tanınmayan satırlar yüzünden eksik kalabilir.
- `by folder` yanılabilir: aynı klasörde kısa süre önce kapanmış başka bir oturumun dosyası tek adaysa o gösterilir.
- Codex'te süreç kaydı kullanılmadığı için aynı klasörde birden fazla Codex süreci veya etkin dosya varsa sonuç `unknown` olur. Codex'in alt ajanları da ayrı dosya yazabildiği için buna yol açabilir.
- Codex'in alt ajanlarının payı ayrılamaz, bu yüzden `SUBAGENTS` Codex'te `unknown` olur. Codex'in sıkıştırılmış (`.jsonl.zst`) dosyaları sayılmaz.
- Arama alanında imleç hep sondadır; metnin ortası düzenlenemez, seçim yapılamaz.
- Penceredeki CPU ve bellek geçmişi program açıkken birikir, kaydedilmez.
- Pencere Linux'ta X11 ile (Xvfb) denendi. Wayland'da ve gerçek ekran kartıyla denenmedi. X sunucusuna bağlanılamazsa GPUI programı hata iletisiyle sonlandırır.
- Token sayıları oturum dosyasının tamamına aittir. Sürdürülen bir oturumda sürecin başlamasından önceki kullanım da görünür.
- `CLAUDE_CONFIG_DIR` ve `CODEX_HOME`, izlenen sürecin değil bu programın ortamından okunur.
- Bellek, süreçlerin RSS değerlerinin toplamıdır. Ortak kullanılan sayfalar birden fazla sayılabilir.
- Yeniden yazma; dosyanın boyu, değişme zamanı, ilk 4 KiB'ı ve okunan son 4 KiB'ı ile anlaşılır. Hem büyüyen hem de yalnızca ortası değişen bir dosya fark edilmez.
- Başka bir adla (örneğin farklı adlı bir sembolik bağla) başlatılan ajanlar listelenmez.
- Başka kullanıcılara ait süreçlerin klasörü okunamayabilir. Böyle satırlarda klasör `unknown` görünür.
- Program `kill -9` ile sonlandırılırsa terminal eski haline dönmez, `reset` komutu düzeltir.

## Simgeler

Penceredeki simgeler [Lucide](https://lucide.dev) projesindendir (ISC, bir kısmı MIT). Lisans metni `assets/icons/LICENSE` dosyasındadır.
