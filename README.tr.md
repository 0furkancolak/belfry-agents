<div align="center">

<img src="assets/logo/logo.svg" width="112" alt="Belfry Agents logosu">

<h1>Belfry Agents</h1>

Hangi Claude Code ve Codex oturumunun çalıştığını, hangisinin sizi bekliyor olabileceğini ve ne kullandığını gösterir.

[Web sitesi](https://belfry-agents.nafru.com/) | [İndirme](https://github.com/0furkancolak/belfry-agents/releases/latest) | [Destek](https://github.com/sponsors/nafrucom)

[English](README.md) | Türkçe | [Deutsch](README.de.md)

[![Sürüm](https://img.shields.io/github/v/release/0furkancolak/belfry-agents)](https://github.com/0furkancolak/belfry-agents/releases/latest)
[![CI](https://github.com/0furkancolak/belfry-agents/actions/workflows/ci.yml/badge.svg)](https://github.com/0furkancolak/belfry-agents/actions/workflows/ci.yml)
[![Lisans: Apache-2.0](https://img.shields.io/badge/licence-Apache--2.0-blue)](LICENSE)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/ekran-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/ekran.png">
  <img src="docs/ekran.png" alt="Belfry Agents penceresi: durum, etkinlik, token, bellek ve işlemci sütunlarıyla on bir ajanın listesi, altında son 7 günün kullanımı, sağda seçili ajanın ayrıntıları. Veriler uydurmadır.">
</picture>

## Hangi sorunu çözer

Bir ajan test yazar, öteki hata arar, sonra ikisini de unutursunuz. Biri yirmi dakikadır onayınızı bekliyordur, öteki üç gündür açık duruyor ve bellek tutuyordur. Hangi projeye ne kadar token gittiği de pencerelerin arasında kaybolur.

Belfry Agents bilgisayarınızdaki bütün Claude Code ve Codex süreçlerini durumu, son hareketi, belleği, işlemcisi ve token'larıyla listeler. Yalnızca okur. Mesaj metnini göstermez ve saklamaz, hiçbir oturumu durdurmaz.

## Özellikler

- **Her ajanın durumu.** Çalışıyor, bekliyor, boşta veya bilinmiyor. Durum, dosya saatlerinden ve işlemci kullanımından tahmin edilir.
- **Zaman ekseninde etkinlik.** Pencere her ajanın ne zaman çalıştığını ve ne zaman sizi beklemiş olabileceğini gösterir.
- **Oturuma göre token.** Girdi, önbellekten okunan girdi ve çıktı görünür. Claude alt ajanlarının payı ayrı sütundadır.
- **Son yedi gün.** `--usage` token'ları gün gün yazar, kapanmış oturumlar da sayılır.
- **Tahmini tutar.** Kendi fiyatlarınızı yazarsanız tutar hesaplanır. Programda hazır fiyat yoktur.
- **Klasöre göre.** Aynı projede açık olan ajanlar tek satırda toplanabilir.
- **Uyarılar.** Bellek için uyarır, isterseniz uzun sessizlik ve yüksek token sayısı için de uyarır.
- **Terminal, pencere ve betikler.** Canlı görünüm, küçük eşi de olan bir pencere, JSON ve CSV çıktısı vardır.

## Kurulum

**macOS** (13 veya üstü, Apple Silicon ve Intel) için [Homebrew](https://brew.sh) kullanılabilir. Terminal komutu da uygulamayla birlikte kurulur:

```sh
brew install --cask 0furkancolak/tap/belfry-agents
```

**Windows** (x86_64) için [Scoop](https://scoop.sh) kullanılabilir:

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install belfry-agents
```

**Kurulum dosyaları** [son sürümün sayfasındadır](https://github.com/0furkancolak/belfry-agents/releases/latest): macOS için `.dmg`, Windows için `setup.exe`, Debian ve Ubuntu için `.deb` (x86_64). Diğer Linux dağıtımları için `.tar.gz` ve `SHA256SUMS` da aynı sayfadadır. Mac paketi imzalıdır ve Apple onaylıdır. Windows dosyaları imzasızdır, bu yüzden elle indirdiğiniz kopyayı açarken Windows uyarı gösterir.

**Kaynaktan** kurmak için Rust 1.95 veya üstü gerekir (pencere 1.101 ile denendi):

```sh
git clone https://github.com/0furkancolak/belfry-agents
cd belfry-agents
cargo install --path . --locked                  # yalnızca terminal
cargo install --path . --locked --features gui   # pencereyle birlikte
```

Debian ve Ubuntu'da pencereyi derlemek için `libfontconfig1-dev`, `libxkbcommon-x11-dev` ve `libwayland-dev` paketleri gerekir.

## Hızlı başlangıç

```sh
belfry-agents                # terminalde canlı görünüm, q çıkar
belfry-agents --gui          # pencereyi açar
belfry-agents --by-folder    # klasör başına bir satır
belfry-agents --usage        # son 7 günün token'ları
belfry-agents --json         # başka programlar için, tablolar için --csv
```

Pencerenin en çok işe yarayan tuşları:

| Tuş | İşlevi |
| --- | --- |
| Yukarı, Aşağı, `Enter` | Ajan seçer, ayrıntılarını gösterir ve gizler |
| `/` veya `Cmd+F` | Klasöre veya süreç numarasına göre arar |
| `F`, `A` | Duruma, programa göre süzer |
| `Z` | Zaman aralığını değiştirir: 30 dakika, 2, 8 veya 24 saat |
| `G` | Klasöre göre gruplar |
| `M` | Küçük pencereyi açar |

Linux ve Windows'ta `Cmd` yerine `Ctrl` kullanılır. Fiyatlar ve uyarılar isteğe bağlı `~/.config/belfry-agents/settings.json` dosyasına yazılır. Buradaki sayılar uydurmadır:

```json
{
  "currency": "USD",
  "prices_per_million_tokens": {
    "model-adi": { "input": 1.0, "cached": 0.1, "output": 5.0 }
  },
  "alerts": { "idle_minutes": 30, "session_tokens": 5000000, "notifications": true }
}
```

## Sınırlar

- Durum bir tahmindir. İzin bekleyen bir ajan ilk dakika `working` görünür, işlemci kullanmayan uzun bir komut `waiting` görünebilir.
- Gerçek Codex oturumlarıyla denenmedi. O bölüm herkese açık anlatımlara göre yazıldı ve uydurma dosyalarla test edildi.
- Oturum dosyalarının biçimi belgelenmemiştir ve değişebilir. Bilinmeyen değer `unknown` olarak görünür, `?` ile biten değer klasöründen tahmin edilmiş bir oturuma aittir.
- Tutar bir tahmindir. İndirimler ve abonelikler hesaba katılmaz.
- Windows'ta testler GitHub'ın Windows Server 2022 makinesinde uydurma ajanlarla koşar. Orada elle ya da gerçek oturumlarla kullanan olmadı.
- Bugünkü pencere Linux'ta henüz çalıştırılmadı.
- macOS'ta Apple M4 ve macOS 27.3 ile denendi. Mac paketinin Intel bölümü yalnızca Rosetta ile açılıp sürümüne bakılarak denendi, gerçek bir Intel Mac'te kullanılmadı. Fareyle tıklama, bildirimler ve pencereden CSV kaydetme denenmedi.

[Listenin tamamı](docs/usage.tr.md#sınırlar) ayrıntılı başvurudadır. Bu proje bağımsızdır, Anthropic veya OpenAI ile bağlantısı yoktur. Claude, Anthropic'in ürünüdür. Codex, OpenAI'ın ürünüdür.

## Belgeler

- [Ayrıntılı başvuru](docs/usage.tr.md): bütün seçenekler ve tuşlar, nasıl çalıştığı, nasıl denendiği, sınırların tamamı
- [Değişiklikler](CHANGELOG.md)
- `belfry-agents --help` seçenekleri terminalde gösterir (İngilizce)

## Katkı

Hataları ve önerilerinizi [issue](https://github.com/0furkancolak/belfry-agents/issues) olarak yazabilirsiniz. Pull request göndermeden önce testler `cargo test --locked` ile çalıştırılabilir. Pencerenin testleri için komuta `--features gui` eklenir. Güvenlik sorunları herkese açık yazılmadan, [SECURITY.md](SECURITY.md) dosyasında anlatıldığı gibi özel olarak bildirilebilir. Diğer konular için [Nafru iletişim sayfası](https://nafru.com/tr/iletisim) kullanılabilir.

## Destek

Belfry Agents size zaman kazandırıyorsa geliştirilmesine [GitHub Sponsors](https://github.com/sponsors/nafrucom) üzerinden destek olabilirsiniz. Destek olsanız da olmasanız da bütün özellikler ücretsiz kalır.

## Lisans

[Apache-2.0](LICENSE). Üçüncü taraf yazılımların lisansları [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt) dosyasındadır. [Nafru](https://nafru.com/tr) tarafından geliştirilir.
