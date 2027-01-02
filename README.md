# Zar Masası

Yapay zekânın DM olduğu, ücretsiz ve açık kaynak bir masaüstü rol yapma oyunu. 5E compatible.
[English below](#english)

Hikâyeyi yapay zekâ anlatır. Zarları, canı, çantayı ve kuralları uygulama tutar. Her turda model önce ne olacağına
karar verir, uygulama zarı atıp kaydı değiştirir, model en son olanı anlatır.
Oynamak için bir yapay zekâ sağlayıcısından aldığın API key yeterli. Uygulama ücretsizdir, kullandığın kadarını
sağlayıcına ödersin.

## Neler var

- Türkçe ve İngilizce oyun
- DM'in karo karo çizdiği, üstünde yürüyebildiğin harita
- 16 sınıf ve 9 ırk. On iki sınıf SRD'den, Simyacı, Rün Kılıcı, Cadı ve Kalkancı bizden. Her sınıf 3. seviyede bir uzmanlık kazanır
- Sıra tabanlı dövüş ekranı ve yanında dövüşen, kendi hikâyesi olan en çok dört yoldaş
- Yetenek zarları, avantaj ve dezavantaj, hasar, ölüm kurtarması
- Kişiler, öğrendiğin sırlar ve oyunla değişen çanta
- Sözleri, ipuçlarını ve eski bölümleri tutan, düzeltebildiğin bir günlük
- Kapatınca kaldığın yerden devam eden maceralar
- DeepSeek, Anthropic ya da OpenAI uyumlu bir servis (OpenRouter, bilgisayarındaki Ollama ve benzerleri)

## Bilinen sınırlar

Bu ilk sürüm:

- Uzmanlıklar sadeleştirilmiştir ve her sınıfta bir tane vardır. Seçim yapılmaz.
- 30 turda bir model sıfırdan başlar ve geçmişi kayıtlardan okur. Kayda geçmemiş ufak ayrıntılar unutulabilir.
- Model metinde ufak bir şey uydurabilir. Bu, zarı, canı ve çantayı değiştirmez.
- Model araç kullanabilmelidir. Ayarlardaki "Bağlantıyı dene" bunu denetler.
- Yalnızca Windows'ta denendi.

## Gizlilik

- Key, Windows'un kimlik kasasında durur. Kayıt dosyasına yazılmaz ve ekranda bir daha gösterilmez.
- Yazdıkların ve maceranın bilgileri, anlatım için seçtiğin sağlayıcıya gider. Başka hiçbir yere gönderilmez.
- Uygulama açılırken yeni sürüm var mı diye GitHub'a sorar. Bu istekte oyununa ait bir bilgi yoktur, GitHub yalnızca IP adresini görür.
- Maceralar bilgisayarında, `%APPDATA%\com.zarmasasi.app` klasöründe durur.

## Geliştirme

Rust, Node.js ve [Tauri'nin ön koşulları](https://v2.tauri.app/start/prerequisites/) gerekir.

    npm install
    npm run tauri dev      # uygulamayı aç
    npm test               # arayüz testleri
    cargo test --workspace # kural, oturum ve kayıt testleri
    npm run tauri build    # kurulum dosyası: target/release/bundle/nsis

Karolar `assets/tiles` içindeki betikle Aseprite'ta çizilir. Eşyalar ve kukla `assets/items` içindeki çizimlerden (SVG) `python assets/items/pack.py` ile paketlenir.

## Lisans

Kod [MIT](LICENSE) lisanslıdır. Kurallar SRD 5.2.1'den gelir, [atıf metni](ATTRIBUTION.md). Yazı tiplerinin
lisansları `src/assets/fonts` içindedir. Bu proje Wizards of the Coast ile bağlantılı değildir.

## English

A free and open source desktop role-playing game with an AI as the DM. 5E compatible. The AI tells the story, while the
app rolls the dice and keeps hit points, the bag and the records. You need an API key from DeepSeek, Anthropic or any
OpenAI compatible service, and you pay that provider for what you use.

Pick one of 16 classes and 9 species. Twelve classes come from the SRD. The Alchemist, Runeblade, Witch and Shieldbearer
are our own. Each class gains one path at level 3. Fights are turn based, and up to four companions fight beside you.

You can play in English or Turkish. The DM draws the map tile by tile and you walk on it. A journal keeps what was said,
the clues and the past chapters, and you can correct it. Close the app and the adventure goes on from where you left.

This is a first version, tested on Windows only. Every 30 turns the model starts fresh and reads the past from the records. Your key stays in the Windows credential store. What you write goes to the
provider you choose and nowhere else. When it starts, the app asks GitHub whether there is a newer version. That request
carries nothing about your game, GitHub only sees your IP address.

The code is under the [MIT licence](LICENSE). The rules come from the SRD 5.2.1, see [ATTRIBUTION.md](ATTRIBUTION.md).
This project is not affiliated with Wizards of the Coast.
