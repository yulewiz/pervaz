# Pervaz

[English](README.md)

Windows 11'in alt çubuğunun yerine geçen, Rust ile yazılmış koyu bir çubuk. Üstünde de kafası yanan küçük bir mum yaşıyor. Adı Fitil.

![Maskotlar çubuğun üstünde, arkada gece treni](gorsel/kapak.webp)

## Neler var

- **Çubuk:** canlı pencere önizlemesi, sürükleyerek sıralama, birden çok ekran. Hep boydan boya durur, gerekince uzar ya da pencere büyüyünce aşağı iner. Dosyayı bir uygulamanın simgesine bırakınca o uygulamayla açılır.
- **Başlat:** arama, sabitlediklerin ve kayıtlı pencere düzenleri. Bir tıkla pencerelerin kaydettiğin yere döner. Her uygulamanın en çok dört penceresini hatırlar. Klasörler, oyunlar, küçültülmüş ya da tam ekran olanlar ve yönetici olarak açılmış pencereler dışında kalır.
- **Alt+Tab:** pencereler canlı görüntüleriyle, tarayıcının sekmeleriyle birlikte. Yazmaya başlayınca pencereleri süzer, rakamla geçer, Delete ile kapatır. Aşağı ok tarayıcının sekmelerine iner.
- **Menüler:** saat ve takvim, ses, Wi-Fi, Bluetooth, ekran parlaklığı, pil, bildirimler. Fare tekeri bir simgenin üstünde dönünce yalnız o uygulamanın sesi değişir.
- **Claude ve Codex limiti:** ne kadar kaldığı çubukta görünür.
- **Haberci:** Claude masaüstü uygulaması ya da ChatGPT uygulamasındaki Codex bir işi bitirince, senden cevap bekleyince maskot simgesine koşup söyler. İkisi ayrı ayrı kapanır.
- **Temalar:** yedi düz renk ve dört hareketli manzara (Kıyı, Sakura, Fırtına, Son Sefer).
- **Klasör pencereleri:** başlık temanın rengini alır, sağ üstte sarı, yeşil ve kırmızı yuvarlak tuşlar durur.
- **Maskotlar:** Fitil, Pervane, Tüplü, Pati, Filiz, Pof ve Manta. Hangi uygulamada olduğunu tanır, ona göre bir şeyler yaparlar. Kapatınca hareketleri belleğe hiç yüklenmez.

58 dilde çalışır, Windows'unkini kendi seçer. İspanyolcanın, Portekizcenin, Fransızcanın, İngilizcenin ve Çincenin bölge farkları ayrı yazıldı. Çeviriler yapay zekâyla hazırlandı. Kulağına yanlış gelen bir şey görürsen [`diller`](diller) klasöründeki dosyayı düzelt ya da bir konu aç.

## Kurulum

### Windows 11

1. [Sürümler](../../releases) sayfasından **Pervaz-Kur.exe** dosyasını indir ve aç. Yaklaşık 365 MB, çoğu yedi maskotun hareketleri.
2. Kurulum imzasız. SmartScreen uyarısı çıkarsa dosyayı bu depodan indirdiğinden emin ol. **Ek bilgi > Yine de çalıştır** seçeneğini kullan.
3. **Kur**, ardından **Pervaz'ı aç** düğmesine bas. Sonraki açılışlarda Başlat menüsünde Pervaz'ı ara.

Maskotlar için Windows'un H.264 çözücüsü gerekir. Windows 11 N'de Media Feature Pack eksikse maskotlar görünmez, sebebi programın yanındaki `pervaz.log` dosyasına yazılır.

İlk açılışta Windows çubuğu görünür. Gizlemek için Pervaz'ın Başlat simgesine sağ tıkla ve **Pervaz ayarları > Sistem > Windows çubuğunu gizle** seçeneğini aç.

- **Kapatmak için** çubukta boş bir yere sağ tıkla ve **Pervaz'ı kapat** de. Windows çubuğu geri gelir. Takılırsa `%LOCALAPPDATA%\Programs\Pervaz` klasöründeki **Windows çubuğunu geri getir** kısayolunu aç.
- **Güncellemek için** yeni kurulum dosyasını açıp **Kur** de. Ayarların korunur.
- **Kaldırmak için** **Ayarlar > Uygulamalar > Yüklü uygulamalar > Pervaz > Kaldır** yolunu izle. Ayarlarını da silmek istersen kutuyu işaretle.
- **Kurulumsuz kullanmak için** **Pervaz-Windows.zip** dosyasının tamamını boş bir klasöre çıkar ve `pervaz.exe` dosyasını aç. Güncellerken Pervaz'ı kapatıp yeni ZIP'i aynı klasöre çıkar. Kaldırırken önce **Pervaz ayarları > Sistem > Bilgisayarla birlikte aç** seçeneğini kapat, Pervaz'dan çık ve klasörü sil.

### Mac (macOS 13 ve üzeri)

**Fitil** menü çubuğunda çalışır. Yalnız maskotlar, Claude ve Codex limitleri ve iki uygulamanın habercisi vardır. Dock'u değiştirmez.

1. [Sürümler](../../releases) sayfasından **Fitil-Mac.dmg** dosyasını indir ve aç. **Fitil**'i **Applications (Uygulamalar)** klasörüne sürükle.
2. Uygulamalar'dan Fitil'i aç. Apple onaylı geliştirici imzası olmadığı için macOS açılışı engelleyebilir. Dosyayı bu depodan indirdiğinden eminsen uyarıyı kapat. **Sistem Ayarları > Gizlilik ve Güvenlik** bölümünde aşağı kaydırıp Fitil için **Yine de Aç** düğmesine bas ve onayla.
3. Maskotun Dock simgelerinin yerini tam bulması için menü çubuğundaki Fitil simgesine tıkla. **İzin ver** düğmesine bas.
4. **Sistem Ayarları > Gizlilik ve Güvenlik > Erişilebilirlik** bölümünde Fitil'i etkinleştir. Listede yoksa **+** ile Uygulamalar'dan ekle.

**Güncellemek için** Fitil menüsünden **Çık** de. Yeni DMG'deki Fitil'i Uygulamalar'a sürükle ve **Değiştir** de. Gerekirse açılış ve izin adımlarını tekrarla.

**Kaldırmak için** Fitil menüsünde **Mac açılınca gelsin** seçeneğini kapat, **Çık** de ve Fitil'i Uygulamalar'dan Çöp Sepeti'ne taşı. Ayarları da gitsin istersen Terminal'de `defaults delete com.pervaz.fitil` yaz.

## Gizlilik

Pervaz'ın sunucusu yok, hesap istemez, hiçbir şey toplamaz.

- **Bilgisayarında kalanlar:** ayarların, sabitlediklerin, pencere düzenlerin, en son açık olan uygulamalar ve yerleri (kaldığın yerden açmak için), bildirimlere en son ne zaman baktığın ve bilinen son Claude limiti. Windows'ta programın yanındaki metin dosyalarında, Mac'te uygulamanın tercihlerinde durur.
- **Gösterilip saklanmayanlar:** son dosyalar ve bildirimler Windows'un kendi listesinden gelir. Tarayıcı sekmelerinin adı yalnız Alt+Tab kullanınca okunur. Bunların hiçbiri diske yazılmaz.
- **Claude ve Codex:** Codex limiti ve haberler bilgisayardaki oturum kayıtlarından okunur. Codex'te işin başladığını, bittiğini, durduğunu ve soru sorduğunu yazan satırlar aranır, sohbette yazılanlar saklanmaz ve gösterilmez. Oturumun adı maskotun balonunda görünür.
- **İnternete çıkan:** yalnız Claude limiti. Açık gelir, arada bir kurulu Claude Code'a `/usage` diye sorar.

Limitler, haberci ve kaldığın yerden açma ayarlardan ayrı ayrı kapanır.

## Kaynaktan derleme

Windows'ta Rust ve MSVC derleme araçları gerekir.

```
cargo build --release
```

Maskotların ve manzaraların kareleri (`*.bin`) büyük olduğu için depoda değil, sürüm paketinin içinde. `pervaz.exe` ile aynı klasörde durmalılar. Bir maskotun dosyası yoksa yerine Fitil gelir, manzara dosyası yoksa hareketli temalar düz kalır. Hepsinin Blender kaynağı burada, yeniden üretilebilir.

Kod ve yorumlar Türkçe.

| Klasör | İçinde |
|---|---|
| `src` | Program |
| `diller` | Çeviriler, Windows ve Mac için ortak. `liste.tsv` her yazının nerede durduğunu ve ne kadar yeri olduğunu söyler |
| `fitil`, `maskot` | Maskotların Blender modelleri ve hareketleri |
| `sahne` | Manzaraların Blender kaynağı |
| `mac` | Fitil'in Mac uygulaması |
| `kurulum` | Windows kurucusu ve paket yazıcısı |
| `paket` | Sürüm betikleri |

### Paketleri hazırlamak

Paketler sürümdeki karelerle hazırlanır. **Pervaz-Windows.zip** içindeki `.bin` dosyalarını `target/surum/veri` klasörüne çıkar ve çalıştır:

```powershell
.\paket\windows.ps1
```

Kurulum dosyası, ZIP ve SHA-256 dosyaları `target/surum` klasörüne yazılır.

Mac paketi için kareleri Windows'ta hazırla (NumPy yüklü Python gerekir), `target/surum/mac` klasörünü Xcode komut satırı araçları olan bir Mac'e taşı ve betiği orada çalıştır:

```
python mac/cevir.py target/surum/veri target/surum/mac
bash paket/mac.sh "/karelerin yolu"
```

### Kareleri yeniden üretmek

Blender 5.3, NumPy ve Pillow yüklü Python, Node.js, Git Bash ve libx264 içeren bir FFmpeg gerekir. Hareketleri `fitil/hareket.js` yazar, `fitil/uret.sh` ve `maskot/tam.sh` çizer, `fitil/paket.py` paketler, ayarlardaki portreleri `maskot/kartlar.sh` hazırlar. Manzaraları `sahne/uret.sh` ile `sahne/bulut.py` çizer, `sahne/paket.py` paketler. Her betiğin ne beklediği başında yazar. Tek bilgisayarda uzun sürer.

### Denemeler

```powershell
$env:PERVAZ_KARELER = (Resolve-Path target/surum/veri).Path
cargo test --release -- --test-threads=1
```

[Claude](https://github.com/claude) ve [Codex](https://github.com/codex) ile birlikte yazıldı. Görüntülerde geçen uygulama adları ve simgeleri kendi sahiplerinindir.

## Lisans

[MIT](LICENSE)
