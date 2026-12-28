# Zar Masası: tasarım

Durum: Cem 2026-12-26'da onayladı, aynı gün masa düzenini ve haritayı değiştirdi. "Zar Masası" geçici isim.

İşaretler: **[Cem]** Cem'in kararı, **[öneri]** Claude'un seçimi, itiraz edilebilir.

## Amaç

TableForge gibi ücretli AI Dungeon Master uygulamalarının yaptığını ücretsiz ve açık kaynak sunmak. Oyuncu uygulamayı kurar, kendi API key'ini girer ve oynar. **[Cem]**

## Hedefler

- Abonelik, hesap, tur limiti veya kilitli özellik yok. **[Cem]**
- İndirilip kurulan masaüstü uygulaması, tarayıcıda oynanmaz. **[Cem]**
- Kuralları kod uygular, AI anlatır. AI zar atamaz, can veya eşya değiştiremez. **[öneri]**
- DM önceki oturumlardaki kişileri, sözleri ve sonuçları hatırlar.
- Türkçe ve İngilizce arayüz ve anlatım. **[öneri]**

## İlk sürümde olmayanlar

- Çok oyunculu (2. sürüm)
- AI ile görsel üretimi. Harita, uygulamayla gelen hazır karolardan kurulur. **[Cem]**
- Portreler, seslendirme, müzik (3. sürüm)
- Telefon, Mac ve Linux paketleri. Kod bunları gereksiz yere engellemez.
- D&D 5e dışındaki sistemler ve yayımlanmış ticari maceralar

## Başarısızlık sayılacak şeyler

- DM'in kural veya sayı uydurması, ölen NPC'yi diri sanması
- Key'in arayüze, kayıt dosyasına, loglara veya başka oyuncuya sızması
- Uygulama çökünce maceranın kaybolması
- TableForge'un ismini, logosunu, metnini, görselini veya kodunu kullanmak

## Yaklaşımlar

| Yol | Artısı | Eksisi |
|---|---|---|
| **Tauri + TypeScript + Rust (seçilen)** | Küçük ve hafif, kural motoru Rust'ta sağlam, telefona açılabilir | Rust katkı vermeyi zorlaştırır |
| Electron + TypeScript | Tek dil, kolay katkı | Büyük kurulum, daha çok RAM |
| Godot | Harita ve efektte güçlü | Yazı ağırlıklı ekranlar zahmetli |

Claude Electron önerdi, Cem Tauri + TypeScript + Rust'ı seçti. **[Cem]**

## Oyuncunun gördüğü

1. **İlk açılış:** dil, AI sağlayıcısı, key ve model seçilir. "Bağlantıyı dene" düğmesi sonucu söyler.
2. **Ana ekran:** maceralar ve karakterler. Sayı sınırı yok.
3. **Karakter yaratma:** tür, sınıf, geçmiş, yetenek puanları, ekipman ve büyüler adım adım seçilir.
4. **Yeni macera:** oyuncu dünyasını anlatır veya hazır başlangıçlardan birini seçer, DM tarzını ve ev kurallarını belirler.
5. **Masa:**

```
+------------------------------+------------------+
| Hikâye                       | Karo harita      |
|  DM: Kapı gıcırdayarak...    |                  |
|  > Kapıyı dinliyorum         |                  |
|  [Algı: d20 14 + 3 = 17]     +------------------+
|                              | Çanta | Karakter |
|  (savaşta: savaş ekranı)     | Kişiler | Günlük |
+------------------------------+                  |
| Ne yapıyorsun?      [Gönder] |                  |
+------------------------------+------------------+
```

Solda hikâye, sağda harita hep ekrandadır, haritanın altında çanta ve diğer sekmeler durur. Savaş başlayınca sol taraf savaş ekranına dönüşür: sıra, düşmanlar, eylemler, zar. Harita sağda kalır, menzil ve kalan hareket üstünde görünür. **[Cem]**

## Harita

- Her karoda bir zemin, isteğe bağlı bir de nesne dokusu vardır. Dokular (çim, parke, kale duvarı, sandık...) bizim çizdiğimiz 32x32 piksel çizimlerdir ve uygulamayla gelir. **[Cem]**
- AI yalnızca hangi karoya hangi dokunun geleceğini ve kişilerin yerini söyler. Listede olmayan doku reddedilir. **[Cem]**
- Bir karonun yürünür olup olmadığına ve görüşü kesip kesmediğine Rust karar verir.
- Oyuncu savaş dışında haritaya tıklayarak yürür, bu AI çağırmaz. Görülmeyen karolar ve üstündekiler arayüze hiç yollanmaz.

## Bir tur nasıl işler

1. Oyuncu ne yaptığını yazar veya savaşta bir eylem seçer.
2. Rust, sahneyi, karakteri, ilgili anıları ve ev kurallarını AI'a yollar.
3. AI gerekirse tanımlı araçlarla istekte bulunur: zar iste, saldır, hasar ver, eşya ver, NPC ekle, savaş başlat, anı kaydet.
4. Rust isteği doğrular. Geçersizse hatayı AI'a döndürür, durum değişmez. Geçerliyse zarı atar ve sonucu uygular.
5. AI kesin sonucu anlatır, metin ekrana akar.
6. Tur tek işlem olarak kaydedilir.

Bir turda araç çağrısı sayısı sınırlıdır **[öneri: 12]**. Bağlantı koparsa tur geri alınır, oyuncunun yazdığı metin kalır ve "tekrar dene" çıkar. Aynı zar yeniden atılmaz.

## Parçalar

**Rust**
- `rules`: saf kural motoru. AI, dosya ve arayüz bilmez. Zar tohumu verilebilir, böylece test edilebilir.
- `content`: SRD verisi (sınıf, büyü, eşya, canavar), veri dosyalarından okunur.
- `session`: tur akışı. Komut alır, olay üretir.
- `ai`: sağlayıcı bağlantıları ve araç çağrıları.
- `memory`: NPC, yer, görev, söz ve oturum özetleri.
- `storage`: SQLite.
- `app`: Tauri komutları. Metni arayüze Tauri Channel ile akıtır.

**TypeScript**
- Svelte 5 + Vite **[öneri]**. Sadece gösterir ve komut yollar, kural hesaplamaz.

**Çok oyunculuya hazırlık:** `session` bir pencereye değil, oyuncu kimliği taşıyan komutlara bağlıdır. 2. sürümde aynı komutlar ağdan gelir. İlk sürümde ağ kodu yazılmaz.

## Kurallar ve içerik

- Kaynak SRD 5.2.1, CC-BY-4.0. Atıf metni resmî PDF'ten alınıp uygulamaya ve depoya konur. SRD dışındaki D&D içeriği kullanılmaz.
- İlk sürüm kapsamı **[öneri]**: 1-5. seviye; Fighter, Rogue, Cleric, Wizard ve bunların SRD alt sınıfları; SRD'deki tüm türler ve geçmişler; bu sınıfların 3. seviyeye kadar SRD büyüleri; CR 5'e kadar canavarlar.
- Motor şunları uygular: yetenek zarları, avantaj, saldırı, hasar ve dirençler, durumlar, konsantrasyon, ölüm kurtarmaları, inisiyatif, eylem ekonomisi, dinlenme, seviye atlama.
- Etkisi henüz kodlanmamış büyü "DM yorumu" etiketiyle gösterilir, otomatik uygulanıyormuş gibi davranılmaz.
- Yol arkadaşı NPC: varsayılan sınır 4.

## DM nasıl davranır

Bu bölüm Cem'in gönderdiği "Sword AF" 1. sezonunun dökümünden çıkarıldı. Hepsi **[öneri]**. Oradaki ev kuralları ve SRD dışı içerik kaynak olarak kullanılmaz.

- **Doğaçlama kişiler kalıcıdır.** DM bir kişiye isim verdiği an kayıt açılır: yer, tavır, verdiği sözler, sağ mı ölü mü.
- **DM sırları ayrı tutulur.** Gizli gerçekler ve henüz karar verilmemiş olasılıklar DM'e özel kayıttadır. Günlükte görünmez, sır hikâyede açığa çıkınca günlüğe geçer. Model sırrı anlatımda erken söyleyebilir; talimatla azaltılır, tamamen engellendiği iddia edilmez.
- **Yaratıcı fikre alan var.** Kuralların kapsamadığı bir fikirde DM tek seferlik karar verebilir: ZS 5-30 arası bir zar, avantaj veya dezavantaj, parti seviyesine göre üst sınırı olan hasar. Karar ekranda "DM kararı" diye görünür. Bu yolla kalıcı güç, seviye veya sınırsız eşya verilemez.
- **Başarısızlık hikâyeyi durdurmaz.** Kaçan zar bedel, tehlike veya yeni bir yol getirir. İlerlemek için gereken bilgi tek bir zara bağlanmaz, bulmacalar birden çok çözüm kabul eder.
- **Sonuçlar dünyada kalır.** Kaçan düşman, yıkılan yer ve partinin ünü olay kaydına yazılır, DM bunları sonraki sahnelerde kullanır.
- **Soru sormak da hamledir.** Arayüz inceleme, sezgi ve soru sorma örnekleri gösterir.
- **Geçmiş hikâyesi oyuna girer.** Karakterin geçmişi DM'e verilir ve ona ait sahneler açılır.
- **Seviye atlama seçilir:** XP veya hikâye dönüm noktası.
- **Oturum başında kısa özet** gösterilir, yalnızca oyuncunun bildiklerini içerir.

## Yakınlık ve ölüm

Cem'in 2026-12-29 kararı.

- Herkesin karaktere karşı iki ayrı değeri vardır: **yakınlık** (-100 ile 100 arası, yeni tanışılan 0) ve ne kadar hızlı ısındığını belirleyen **çarpan**. Ruh hâli ayrıca tutulur ve zamanla sakinleşir. AI yalnızca kimin, hangi yönde ve ne güçte etkilendiğini söyler; sayıları program tutar.
- Aşk yoldaşlarla da başkalarıyla da olabilir: yakınlık en az 60 olmalı, ikisi de istemeli, ikisi de yetişkin olmalı. Yetişkin olduğu kayıtlı olmayan biri yetişkin sayılmaz. Mahrem anlar anlatılmaz.
- Karakter ölür ve yoldaşı kalmışsa oyuncu bir yoldaşıyla ya da ekibe katılan yeni biriyle sürdürür. Bedeli: 1 seviye düşük başlar, bütün ilişkiler 0'dan kurulur. Eşyalar, görevler ve hikâye kalır.
- Yeni gelen ölenin ailesinden ya da dostuysa, ölene yakın olanlar ona hızlı, arası kötü olanlar yavaş ısınır. Ölene çok yakın olanların mutluluğu düşer ve yas tutarlar.
- Yoldaş kalmamışsa macera biter.

## AI

- İki bağlantı türü **[öneri]**: Anthropic API ve OpenAI uyumlu API. İkincisi adres değiştirerek OpenRouter gibi servisleri ve Ollama gibi yerel modelleri kapsar.
- Model araç çağrısını desteklemelidir. Bağlantı denemesi bunu da kontrol eder.
- Sağlayıcı kullanım bildirirse her macerada harcanan token görünür.

## Hafıza

Her turda tüm geçmiş yollanmaz. Son turlar, güncel sahne, oturum özetleri ve sahneyle ilgili anılar yollanır. Anılar yapılandırılmış kayıttır ve SQLite tam metin aramasıyla bulunur **[öneri]**. Oyuncu günlükten anıları görür, düzeltir ve siler. DM sırları günlükte yer almaz.

## Güvenlik ve gizlilik

- Key işletim sisteminin kimlik kasasında durur (Windows Credential Manager). Kaydedildikten sonra arayüze geri verilmez, SQLite'a ve loglara yazılmaz.
- AI istekleri yalnızca Rust'tan çıkar.
- Oyun metni seçilen AI sağlayıcısına gider, ilk açılışta bu söylenir. Telemetri yok.
- AI çıktısı HTML olarak çalıştırılmaz.

## Test

- `rules` için sabit tohumlu birim testleri, SRD'deki her kural ailesi için örnekler.
- `session` için sahte AI: geçersiz araç, kopan bağlantı, sonsuz araç döngüsü.
- Key'in kayda, loga ve arayüze çıkmadığını doğrulayan testler.
- DM sırlarının günlük ve oturum özeti verisine girmediğini, sınır dışı "DM kararı" isteklerinin reddedildiğini doğrulayan testler.
- Bitti ölçütü: yeni karakterle 30 turluk, en az bir savaş ve bir seviye atlama içeren macera oynanır; uygulama kapatılıp açılınca can, eşya ve NPC'ler yerindedir.

## Yol haritası

1. Tek kişilik çekirdek (bu belge). **[öneri]**
2. Davet koduyla 6 kişiye kadar oyun, canlı veya sırayla. Herkes uygulamayı kurar, key hostta kalır. İnternet üzerinden bağlantı yöntemi o sürümün tasarımında seçilir.
3. Portre, seslendirme, müzik. Kalan sınıflar ve seviyeler araya girebilir.

2 ve 3 için ayrı tasarım yazılır.

## Lisans ve dağıtım

Kod MIT **[öneri]**. Kurulum dosyası GitHub Releases'ten verilir. İlk sürüm imzasızdır, Windows uyarı gösterebilir. Depoyu GitHub'a yüklemek ayrıca Cem'in onayını ister.

## Yapana bırakılanlar

Kütüphane seçimleri, veritabanı şeması, araçların kesin alanları, harita çizim yöntemi ve görsel tasarım. Görsel yön kodlanmadan önce Cem'e taslak olarak gösterilir.
