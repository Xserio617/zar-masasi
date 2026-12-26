# Zar Masası

Yapay zekânın DM olduğu, ücretsiz ve açık kaynak bir masaüstü rol yapma oyunu. 5E compatible.
[English below](#english)

Hikâyeyi yapay zekâ anlatır. Zarları, canı ve kuralları uygulama tutar: model sonuç uyduramaz, yalnızca zar ister.
Oynamak için bir yapay zekâ sağlayıcısından aldığın API key yeterli. Uygulama ücretsizdir, kullandığın kadarını
sağlayıcına ödersin.

## Neler var

- Türkçe ve İngilizce oyun
- DM'in karo karo çizdiği, üstünde yürüyebildiğin harita
- Yetenek zarları, avantaj ve dezavantaj, hasar, ölüm kurtarması
- Kişiler, öğrendiğin sırlar ve çanta
- Kapatınca kaldığın yerden devam eden maceralar
- Anthropic ya da OpenAI uyumlu bir servis (OpenRouter, bilgisayarındaki Ollama ve benzerleri)

## Bilinen sınırlar

Bu ilk sürüm. Savaş ekranı, karakter yaratma ve uzun süreli hafıza henüz yok:

- Hazır bir insan savaşçıyla oynarsın, çantası değişmez.
- DM son 10 turun metnini, kayıtlı kişileri ve sırları bilir; daha eski konuşmaları hatırlamaz.
- Model araç kullanabilmelidir. Ayarlardaki "Bağlantıyı dene" bunu denetler.
- Yalnızca Windows'ta denendi.

## Gizlilik

- Key, Windows'un kimlik kasasında durur. Kayıt dosyasına yazılmaz ve ekranda bir daha gösterilmez.
- Yazdıkların ve maceranın bilgileri, anlatım için seçtiğin sağlayıcıya gider. Başka hiçbir yere veri gönderilmez.
- Maceralar bilgisayarında, `%APPDATA%\com.zarmasasi.app` klasöründe durur.

## Geliştirme

Rust, Node.js ve [Tauri'nin ön koşulları](https://v2.tauri.app/start/prerequisites/) gerekir.

    npm install
    npm run tauri dev      # uygulamayı aç
    npm test               # arayüz testleri
    cargo test --workspace # kural, oturum ve kayıt testleri
    npm run tauri build    # kurulum dosyası: target/release/bundle/nsis

Karolar `assets/tiles` içindeki betikle Aseprite'ta çizilir.

## Lisans

Kod [MIT](LICENSE) lisanslıdır. Kurallar SRD 5.2.1'den gelir, [atıf metni](ATTRIBUTION.md). Yazı tiplerinin
lisansları `src/assets/fonts` içindedir. Bu proje Wizards of the Coast ile bağlantılı değildir.

## English

A free and open source desktop role-playing game with an AI as the DM. 5E compatible. The AI tells the story, while the
app rolls the dice and keeps hit points and rules, so the model cannot make up results. You need an API key from
Anthropic or from any OpenAI compatible service, and you pay that provider for what you use.

This is a first version, tested on Windows only: you play a ready-made human fighter, and there is no combat screen,
character creation or long-term memory yet. Your key stays in the Windows credential store. What you write goes to the
provider you choose and nowhere else.

The code is under the [MIT licence](LICENSE). The rules come from the SRD 5.2.1, see [ATTRIBUTION.md](ATTRIBUTION.md).
This project is not affiliated with Wizards of the Coast.
