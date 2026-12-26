# belfry-agents

<img src="assets/logo/logo.svg" alt="belfry-agents logosu: içinde çan görünen bir çan kulesi" width="128">

[English](README.en.md)

Bilgisayarda açık olan Claude Code ve Codex süreçlerini gösterir: hangisi çalışıyor, hangisi sizi bekliyor olabilir, ne kadar bellek, CPU ve token kullanıyor. Yalnızca okur. Mesaj içeriğini göstermez ve saklamaz, oturumları durdurmaz.

![belfry-agents penceresi, açık renkler, uydurma verilerle: ortada ajan listesi ve son 7 gün, sağda seçili ajanın ayrıntıları](docs/ekran.png)

## Kurulum

**macOS**, [Homebrew](https://brew.sh) ile. Paket Apple Silicon ve Intel işlemcide çalışır:

```sh
brew install --cask 0furkancolak/tap/belfry-agents
```

**Linux** için paket Releases sayfasındadır.

**Windows**, [Scoop](https://scoop.sh) ile:

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install belfry-agents
```

Kurulum dosyaları [son sürümün sayfasında](https://github.com/0furkancolak/belfry-agents/releases/latest): Mac için `.dmg`, Windows için `-setup.exe`, Debian ve Ubuntu için `.deb`. Windows dosyası imzasız olduğu için ilk açılışta uyarı çıkar.

Paketler [Releases](https://github.com/0furkancolak/belfry-agents/releases) sayfasından elle de indirilebilir: Mac ve Windows için `.zip`, 64 bit Linux için `.tar.gz`.

- **macOS 13 ve üstü.** Paketteki `Belfry Agents.app` Applications klasörüne taşınıp çift tıklanınca pencere açılır. Terminal için aynı paketteki `belfry-agents` programı kullanılabilir. Paket Apple Silicon ve Intel işlemcide çalışır, imzalı ve Apple onaylıdır.
- **Linux.** Paketteki program `libxkbcommon-x11-0` paketini ister (Debian ve Ubuntu adı), pencere için ayrıca `libvulkan1 mesa-vulkan-drivers` ve bir yazı tipi. Uygulama menüsüne eklemek için, paketin klasöründe:

  ```sh
  install -Dm755 belfry-agents ~/.local/bin/belfry-agents
  install -Dm644 belfry-agents.desktop ~/.local/share/applications/belfry-agents.desktop
  install -Dm644 belfry-agents.svg ~/.local/share/icons/hicolor/scalable/apps/belfry-agents.svg
  ```

  `~/.local/bin`, oturumunuzun `PATH` değişkeninde olmalıdır.
- **Windows (x86_64).** Paketteki `belfry-agents.exe`, `PATH` üzerindeki bir klasöre kopyalanabilir. Pencere `belfry-agents --gui` ile açılır. Paket imzasızdır, elle indirilirse Windows ilk açılışta uyarır.
- **Kaynaktan.** `cargo install --path . --locked --features gui`, penceresiz sürüm için `--features gui` olmadan. Paketi `packaging/package.sh` üretir.

## Çalıştırma

Rust 1.95 veya üstü gerekir. Pencere Rust 1.101 ile denendi, daha eski sürümler yetmeyebilir.

```sh
cargo run --release                             # canlı terminal ekranı, q ile çıkılır
cargo run --release -- --once                   # tabloyu bir kez yazar
cargo run --release -- --by-folder              # her klasör için bir satır yazar
cargo run --release -- --json                   # başka programlar için JSON yazar
cargo run --release -- --csv                    # tablolama programları için CSV yazar
cargo run --release -- --usage                  # son 7 günün token özetini yazar
cargo run --release --features gui -- --gui     # pencereyi açar
```

Pencere, varsayılanda kapalı olan `gui` özelliğiyle derlenir. Debian ve Ubuntu'da şu paketler gerekir: `libvulkan1 mesa-vulkan-drivers libfontconfig1-dev libxkbcommon-x11-dev libwayland-dev`.

Örnek çıktı (yollar ve sayılar uydurmadır):

```text
AGENT   PID   MEMORY    CPU  RUNNING    INPUT   CACHED   OUTPUT  SUBAGENTS  STATUS    LAST ACTIVITY  SESSION    FOLDER
claude  372  612 MiB  12.3%   2h 05m   102.1k     1.2M    57.6k     138.2k  working          4s ago  exact      ~/projeler/site
claude  990  301 MiB   0.0%   3d 04h  unknown  unknown  unknown    unknown  unknown         unknown  unknown    ~/projeler/api
codex   981  148 MiB   0.4%  16m 40s    2.0k?    3.0k?     654?    unknown  waiting?    1m 10s ago?  by folder  ~/projeler/api

Total 1.0 GiB of 16.0 GiB (6.5%)
```

| Seçenek | Anlamı |
| --- | --- |
| `--once` | Tabloyu bir kez yazar ve çıkar. Çıktı terminal değilse bu kip kendiliğinden seçilir. |
| `--by-folder` | Aynı klasörde çalışan ajanları toplar ve bir kez yazar. `KNOWN` sütunu, token toplamının kaç ajanı içerdiğini gösterir. |
| `--json` | Ajanları ve klasör toplamlarını bir kez JSON olarak yazar. Bilinmeyen değerler `null` olur. |
| `--csv` | Ajanları bir kez CSV olarak yazar. Bilinmeyen değerler boş kalır. |
| `--usage` | Son 7 günün token toplamlarını, kapanmış oturumlarla birlikte gün gün yazar. |
| `--gui` | Pencereyi açar. |
| `--interval <SANİYE>` | Canlı ekranın ve pencerenin yenilenme aralığı, 1 ile 3600 arası. Varsayılan 2. |
| `--warn-percent <N>` | Toplam bellek fiziksel belleğin yüzde N'ine ulaşınca uyarır, 1 ile 100 arası. Varsayılan 50. |

Değerler `--interval=3` biçiminde de yazılabilir.

**Canlı ekran.** Dar terminalde sığmayan sütunlar gizlenir ve kaç sütunun gizlendiği alt satırda yazar; sayılar yarım gösterilmez. Uzun klasör adları `…` ile kısaltılır. Terminal penceresi kapanırsa program da biter. Sıralama değişse de seçim aynı süreçte kalır, süreç biterse yakındaki satıra geçer.

| Tuş | Canlı ekrandaki işi |
| --- | --- |
| Yukarı, Aşağı veya `k`, `j` | Satır seçer |
| Sağ, Sol veya `s`, `S` | Sıralanan sütunu değiştirir |
| `r` | Sırayı ters çevirir |
| `/` | Arar. `Enter` aramayı tutar, `Esc` temizler. |
| `f` | Yalnızca bir durumu gösterir: bekleyen, çalışan, boşta, bilinmeyen, hepsi |
| `q`, `Esc` veya `Ctrl+C` | Çıkar |

**Pencere.** Üstte arama, onun altında süzgeçler durur: durumlar ajan sayılarıyla, programlar ve etkinlik çizgisinin zaman aralığı. Süzgecin altındaki satır bütün ajanların toplamını gösterir: bellek (çubuktaki çizgi uyarı eşiğidir), CPU, dakikadaki yeni token, toplam token ve fiyat yazdıysanız tahmini tutar.

- **Liste:** Her satır bir ajandır: proje klasörü, program, durum, etkinlik, token, bellek, CPU ve çalışma süresi. Sütun başlığına tıklayınca liste ona göre sıralanır. Etkinlik çizgisinde gri bloklar çalıştığı, sarı blok sizi bekliyor olabileceği zamandır, mavi çubuklar yeni token'lardır. Çubukların ölçeği bütün satırlarda aynıdır.
- **Ayrıntılar:** Seçili ajanın durumu, CPU ve bellek grafikleri, token dağılımı, modelleri ve klasör düğmeleri sağda durur. Araç çubuğundaki düğme veya `Enter` paneli gizler ve gösterir.
- **Son 7 gün:** Listenin altında gün gün yeni token'lar vardır; gri kısım Codex'in payıdır.
- **Menü:** Sağ üstteki üç noktalı düğmede CSV kaydetme, gruplama, küçük pencere ve renk seçimi gibi komutlar bulunur. macOS'ta aynı komutlar menü çubuğundaki File ve View menülerinde de vardır.

Dar pencerede ayrıntılar listenin altına iner, pencere hem dar hem alçaksa listenin yerini alır. Yer azaldıkça bazı sütunlar, toplamlar ve 7 günlük özet gizlenir; gizlenen süzgeçler menüden ve tuşlarla kullanılabilir. Renkler sistemin açık veya koyu temasını izler, menüden elle de seçilebilir. Elle seçilen renk kaydedilmez.

![belfry-agents penceresi, koyu renkler, uydurma verilerle](docs/ekran-koyu.png)

**Küçük pencere.** `M` ile açılan küçük pencere kaç ajanın çalıştığını ve beklediğini, bekleyenlerin adını ve belleği gösterir. Büyük pencere kapatılsa da açık kalır ve onu yeniden açabilir. macOS'ta diğer pencerelerin üstünde açılır, Linux'ta yalnızca programın kendi büyük penceresinin üstünde kalır. Windows'ta bu davranış denenmedi.

| Tuş | Penceredeki işi |
| --- | --- |
| Yukarı, Aşağı veya `K`, `J` | Satır seçer |
| `Enter` veya `Cmd+I` | Ayrıntıları gösterir ve gizler |
| Sol, Sağ | Sıralamayı değiştirir: durum, bellek, CPU, süre, son hareket, klasör |
| `R` | Sırayı ters çevirir |
| `F`, `A`, `D` | Duruma, programa, seçili klasöre göre süzer (`A` için `Cmd+P`, `D` için `Cmd+D` de olur) |
| `Esc` | Bütün filtreleri kaldırır |
| `Z` veya `Cmd+R` | Zaman aralığını değiştirir: 30 dakika, 2, 8 ve 24 saat |
| `G` veya `Cmd+G` | Klasöre göre gruplar |
| `C`, `O` veya `Shift+Cmd+C`, `Shift+Cmd+R` | Seçili klasörün yolunu kopyalar, klasörü dosya yöneticisinde (macOS'ta Finder) gösterir |
| `E` veya `Cmd+E` | Görünen ajanları CSV olarak kaydeder |
| `M` veya `Shift+Cmd+M` | Küçük pencereyi açar ve kapatır |
| `T` veya `Cmd+T` | Renkleri değiştirir: sistem, açık, koyu |
| `/` veya `Cmd+F` | Aramaya geçer. `Enter` listeye döner, `Esc` aramayı temizler. Seçme, kopyalama, kesme ve yapıştırma çalışır. |
| `Tab`, `Enter` | Düğmeler arasında gezer, seçer |
| `Cmd+W` | Etkin pencereyi kapatır. Son pencere kapanınca program biter. |
| `Cmd+Q` | Çıkar |

Linux ve Windows'ta `Cmd` yerine `Ctrl` kullanılır.

## Ayarlar

Ayar dosyası isteğe bağlıdır, program onu yalnızca okur: `$XDG_CONFIG_HOME/belfry-agents/settings.json`, yoksa `~/.config/belfry-agents/settings.json` (macOS'ta da, Windows'ta `%USERPROFILE%\.config\belfry-agents\settings.json`). Bütün alanlar isteğe bağlıdır. Yanlış yazılmış bir alan sessizce atlanmaz: komutlar hatayı söyleyip durur, pencere hatayı üstte gösterir ve ayarları kullanmadan açılır.

```json
{
  "currency": "USD",
  "prices_per_million_tokens": {
    "model-adi": { "input": 1.0, "cached": 0.1, "output": 5.0 }
  },
  "alerts": { "idle_minutes": 30, "session_tokens": 5000000, "notifications": true }
}
```

- **Fiyatlar.** Programda hazır fiyat yoktur, örnekteki sayılar uydurmadır. Ad, modelin tam adı veya başı olabilir; en uzun eşleşme kullanılır. Kullanılan bir modelin fiyatı yoksa tutarın yanına `+` konur, yani gerçek tutar daha yüksektir.
- **Uyarılar.** Bellek uyarısı `--warn-percent` ile her zaman açıktır. `idle_minutes` uzun süre sessiz kalan, `session_tokens` bu kadar token'a ulaşan oturumlar için uyarır. Uyarılar canlı ekranın ilk satırında ve pencerede görünür. `notifications` açılırsa pencere, yeni her uyarı için bir kez sistem bildirimi gönderir.

## Nasıl çalışır

**Süreçler.** Süreç listesi `sysinfo` ile okunur. `claude` veya `codex` adıyla başlatılan programlar ve `node` ile çalışan sürümleri listelenir. Kabuk sarmalayıcıları ve başlatıcılar ayrı satır olmaz, başlattıkları ajanın satırına eklenir. Windows'ta `.exe` uzantısı ada katılmaz ve aynı adı (`claude.exe`) taşıyan Claude masaüstü uygulaması kurulduğu klasörden tanınıp listelenmez. Komut satırında istem metni bulunabileceği için argümanlar yalnızca programı tanımakta kullanılır, ekrana yazılmaz.

**Bellek ve CPU.** Her satır, alt süreçlerin tamamını da içerir. CPU'da yüzde 100 bir tam çekirdektir. Bir ajan başka bir ajanın içinde çalışıyorsa ikisinin de satırı vardır, ama toplamda her süreç bir kez sayılır.

**Token'lar.** `INPUT` önbellekten gelmeyen girdi (önbelleğe yazılan kısım dahil), `CACHED` önbellekten okunan girdi, `OUTPUT` çıktıdır.
- Claude Code: `$CLAUDE_CONFIG_DIR/projects/*/*.jsonl` (varsayılan `~/.claude`). Aynı yanıt birkaç satırda tekrarlandığı için mesaj kimliğine göre bir kez sayılır.
- Claude alt ajanları: `<oturum>/subagents/` altındaki dosyalar. Payları `SUBAGENTS` sütununda ayrıca görünür ve oturumun toplamına dahildir. Birden fazla dosyada geçen yanıt bir kez sayılır.
- Codex: `$CODEX_HOME/sessions` (varsayılan `~/.codex`). Dosyadaki son birikimli toplam alınır.

Dosyalar artımlı okunur: her yenilemede yalnızca eklenen satırlara bakılır. Dosya kısalır, yerine başkası konur veya içeriği yeniden yazılırsa baştan okunur. Tanınmayan satırlar ve 16 MiB'den uzun satırlar atlanır.

**Arayüzler.** Terminal ekranı, düz çıktı, JSON ve pencere aynı ölçümü kullanır. Canlı ekranda ve pencerede ölçüm ayrı bir iş parçacığında yapılır, bu yüzden büyük dosyalar okunurken arayüz donmaz. Pencere her süreç için en çok 600 ölçüm saklar ve biten süreçleri unutur.

**Durum.** Çalışma ve bekleme bilgisi bir tahmindir, oturum dosyasındaki satırların saatinden ve türünden çıkarılır; mesaj metnine bakılmaz.
- `working`: Son yanıt bitmemiş ve son bir dakikada satır yazılmış ya da CPU en az yüzde 10.
- `waiting`: Son yanıt bitmiş ya da bir süredir hiçbir şey olmuyor. Ajan sizi veya bir izni bekliyor olabilir.
- `idle`: 15 dakikadır satır yazılmamış ve çalıştığına dair bir işaret yok.
- `unknown`: Oturum bilinmiyor.

Zaman çizgisinde, yanıt sürerken 5 dakikaya kadar olan aralar çalışma sayılır.

**Token hızı, modeller ve günler.** Yeni token, önbellekten gelmeyen girdi ile çıktının toplamıdır. Dakikadaki hız son 5 dakikanın ortalamasıdır. Model adı oturum dosyasından okunur. 7 günlük özet, son 7 günde değişen bütün oturum dosyalarından yerel takvim gününe göre hesaplanır; pencerede dakikada bir yenilenir. Program bunun için ayrıca bir dosya saklamaz.

**Çift tıklama.** Program bir macOS uygulama paketinin içinden (`.app/Contents/MacOS/`) çalıştırılırsa ve çıktı seçeneği verilmezse terminal ekranı yerine pencereyi açar.

**Süreç ile oturumun eşleşmesi.** `SESSION` sütunu eşleşmenin ne kadar kesin olduğunu gösterir:
- `exact`: Claude Code'un kendi süreç kaydı (`~/.claude/sessions/<pid>.json`) oturumu adıyla belirtiyor.
- `by folder`: Kayıt yok. Klasörde tek süreç var ve süreç başladıktan sonra değişen tek oturum dosyası bu. Bu bir tahmindir; dar ekranda `SESSION` sütunu gizlense de belli olsun diye değerlerin sonuna `?` konur.
- `unknown`: Eşleşme bulunamadı veya birden fazla aday var. Tahmin yapılmaz, token ve son hareket de `unknown` olur.

## Sınırlar

- **macOS'ta denenenler** (macOS 27.3, Apple M4): Bütün komut satırı kipleri, canlı ekran ve pencere. Süreç listesi, alt süreçlerle birlikte bellek ve çalışma süresi `ps` ile, klasörler `lsof` ile karşılaştırıldı. Yazılmakta olan, bozuk, okunamayan ve 280 MB'lık oturum dosyaları, 3000 dosya ve 256 açık dosya sınırı uydurma verilerle denendi. Terminalin kapanması, sinyaller ve `nohup` gibi SIGHUP'ın yok sayılması denendi. Pencerede açık ve koyu renkler, Retina ekran, küçük boyutlar, menü çubuğu, `Cmd` kısayolları ve küçük pencere denendi; son pencere kapanınca program da bitti.
- **macOS'ta denenmeyenler:** Gerçek bir Intel Mac (Intel sürümü Rosetta ile denendi). Fareyle tıklama ve sürükleme, sistem bildirimleri, klasörü Finder'da gösterme, yolu panoya kopyalama, CSV dosyasının kaydedilmesi (kaydetme penceresinin açıldığı görüldü), tam ekran ve program açıkken sistem temasının değişmesi.
- **Windows'ta** testler GitHub'ın Windows Server 2022 makinesinde uydurma ajanlarla koşar. Pencere orada ekran kartı olmadan açılıp ekran görüntüsüne bakıldı. Programı orada elle kullanan olmadı; gerçek Claude Code veya Codex ile, bildirimlerle ve masaüstü uygulamasıyla birlikte denenmedi.
- Windows'ta npm'in kurduğu `claude.cmd` ve `codex.cmd` dosyalarını çalıştıran `cmd.exe` süreci ajanın belleğine katılmaz. Yönetici olarak başlatılan bir ajan, yönetici olmayan belfry-agents'a görünmeyebilir.
- Windows'ta terminalden açılan pencere, o terminal kapatılırsa kapanır.
- **Gerçek Codex ile denenmedi.** Codex okuyucusu, herkese açık anlatımlardaki biçime göre yazıldı ve uydurma dosyalarla test edildi. Claude Code tarafı gerçek süreçlerle denendi.
- Oturum dosyalarının ve süreç kaydının biçimi belgelenmemiştir. Biçim değişirse değerler `unknown` olabilir veya tanınmayan satırlar yüzünden eksik kalabilir.
- `by folder` yanılabilir: aynı klasörde kısa süre önce kapanmış başka bir oturumun dosyası tek adaysa o gösterilir.
- Codex'te süreç kaydı kullanılmadığı için aynı klasörde birden fazla Codex süreci veya etkin dosya varsa sonuç `unknown` olur. Codex'in alt ajanları da ayrı dosya yazabildiği için buna yol açabilir.
- Codex'in alt ajanlarının payı ayrılamaz, bu yüzden `SUBAGENTS` Codex'te `unknown` olur. Codex'in sıkıştırılmış (`.jsonl.zst`) dosyaları sayılmaz.
- Durum bir tahmindir. İzin bekleyen bir ajan ilk bir dakika `working` görünür; uzun süren ama CPU kullanmayan bir komut `waiting` görünebilir. Codex durumu yalnızca uydurma dosyalarla denendi.
- Tutar bir tahmindir. Önbelleğe yazılan girdi, girdi fiyatıyla hesaplanır; indirimler ve abonelikler hesaba katılmaz.
- Eski oturum dosyaları silinmişse 7 günlük özette o kullanım eksik kalır. Çok sayıda dosya varsa ilk hesap zaman alır. Codex'te dallanan oturumlar aynı kullanımı iki dosyada taşıyorsa iki kez sayılabilir.
- Terminal ekranında zaman çizgisi, tutar ve model yoktur; bunlar pencerede, `--csv` ve `--json` çıktısındadır (tutar JSON'da yoktur).
- Sistem bildirimleri, klasörü dosya yöneticisinde gösterme ve CSV kaydetme penceresi Linux'ta da denenmedi, çünkü deneme ortamında masaüstü hizmetleri yoktu. macOS bildirimleri yalnızca uygulama paketinden (`.app`) kabul ettiği için `cargo` ile kurulan programda görünmeyebilir. Dosya penceresi açılamazsa program `--csv` seçeneğini önerir.
- Arama alanında imleç kelime kelime ilerletilemez, geri alma yoktur.
- Penceredeki CPU ve bellek geçmişi program açıkken birikir, kaydedilmez.
- Pencerenin eski görünümü Linux'ta X11 ile (Xvfb) denendi. Bugünkü görünüm ve ekran sunucusuna ulaşılamadığında verilen hata iletisi Linux'ta henüz çalıştırılmadı; hata iletisinin testleri CI'da çalışır. Wayland'da ve gerçek ekran kartıyla denenmedi.
- Token sayıları oturum dosyasının tamamına aittir. Sürdürülen bir oturumda sürecin başlamasından önceki kullanım da görünür.
- `CLAUDE_CONFIG_DIR` ve `CODEX_HOME`, izlenen sürecin değil bu programın ortamından okunur. Çift tıklamayla açılan program, kabuk ayarlarınızdaki değerleri görmez ve varsayılan klasörlere bakar.
- Bellek, süreçlerin RSS değerlerinin toplamıdır. Ortak kullanılan sayfalar birden fazla sayılabilir.
- Yeniden yazma; dosyanın boyu, değişme zamanı, ilk 4 KiB'ı ve okunan son 4 KiB'ı ile anlaşılır. Hem büyüyen hem de yalnızca ortası değişen bir dosya fark edilmez.
- Başka bir adla (örneğin farklı adlı bir sembolik bağla) başlatılan ajanlar listelenmez.
- Başka kullanıcılara ait süreçlerin klasörü okunamayabilir. Böyle satırlarda klasör `unknown` görünür.
- Program `kill -9` ile sonlandırılırsa terminal eski haline dönmez, `reset` komutu düzeltir.

## Lisans

[Apache-2.0](LICENSE). Kullanılan açık kaynak kitaplıkların lisansları [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt) dosyasındadır. Güvenlik sorunları için [SECURITY.md](SECURITY.md), değişiklikler için [CHANGELOG.md](CHANGELOG.md) okunabilir.

Bu proje bağımsızdır; Anthropic veya OpenAI ile bağlantısı yoktur. Claude, Anthropic'in; Codex, OpenAI'ın ürünüdür.

## Simgeler

Penceredeki simgeler [Lucide](https://lucide.dev) projesindendir (ISC, bir kısmı MIT). Lisans metni `assets/icons/LICENSE` dosyasındadır.
