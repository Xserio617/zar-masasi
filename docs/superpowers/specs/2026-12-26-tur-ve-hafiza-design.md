# Tur düzeni ve hafıza

Ana belge: `2026-12-26-zar-masasi-design.md`. Çelişirlerse tur, hafıza ve sağlayıcı konularında bu belge geçerlidir.
**[Cem]** Cem'in kararı, **[öneri]** benim seçimim.

## Neden

En büyük korku modelin uydurması. **[Cem]** Uzun oyunda model eski olayları unutur, olmayan eşya kullandırır, sonucu kafasından yazar. Amaç, model yanılsa bile kaydın doğru kalması.

## Kim neye karar verir

- **Model iki şeye karar verir:** oyuncunun yazdığının ne anlama geldiği ile bunun sonucunda ne olacağı, bir de oyuncuya gidecek metin. **[Cem]**
- **Kod gerisini yapar:** zar, can, çanta, harita, kişiler, sırlar, hafıza. Kayıt yalnızca kodda durur.

## Bir tur

1. **Yorum.** Model oyuncunun metnini okur. Gereken bilgiyi ister (aşağıda). Sonra tek bir karar verir: ne deneniyor, zar gerekiyor mu, zorluğu ne, başarırsa ne olur, başaramazsa ne olur. İki sonucu da zardan önce yazar. Bu adımdaki metin oyuncuya gösterilmez.
2. **Uygulama.** Kod kararı denetler. Geçersizse nedenini söyleyip geri çevirir, durum değişmez. Geçerliyse zarı atar ve yalnızca gerçekleşen tarafı uygular.
3. **Metin.** Model gerçekleşenleri alır ve anlatır. Bu adımda araç yoktur, hiçbir kayıt değişemez. Metin ekrana akar.

Tur tek işlem olarak kaydedilir. Kopan bağlantıda tur geri alınır, tekrar denemede aynı zar gelir. Bir turda en çok 12 araç çağrısı kuralı sürer.

## Bilgi lazım olunca gider

Çanta, statlar ve eski kayıtlar her tur gönderilmez. **[Cem]** Model bir şeyle işlem yapacaksa önce onu okur:

| Konu | Ne zaman zorunlu |
|---|---|
| Çanta | Eşya bulma, alma, verme, kullanma, satma, para |
| Karakter | Can değişimi, statlara bakan kararlar |
| Kişi | O kişinin kaydını değiştirme, onunla ilgili sonuç yazma |
| Eski olaylar | Geçmişteki bir söze ya da olaya dayanma |

- **Zorunluluğu kod sağlar.** **[Cem]** Bu tur okunmadan yapılan işlem reddedilir. Ret cevabının içinde güncel bilgi de gelir, böylece ikinci deneme doğru bilgiyle yapılır.
- **Unutma payı kapatılır. [öneri]** Kararda "eşya kullanıyor mu" ve "adı geçen kişiler" alanları boş bırakılamaz. Eşya kullanılıyorsa ya da kayıtlı biri geçiyorsa kod o bilgiyi metin adımına kendisi ekler.
- **Kimse uzaktan konuşmaz.** Karar, karakterin yanında kimlerin olduğunu da söyler. Kişinin kayıtlı yeri sahneyle tutmuyorsa kod kararı reddeder: ya sahne taşınır, ya kişi gelir, ya da o turda konuşmaz. Birlikte yola çıkan kişinin yeri kendiliğinden güncellenir.
- **Okunan çanta anlatıma da gider.** Model çantayı okuduysa metin adımı da görür ve onda olmayan bir şey anlatamaz.
- **Başarısız zar istenen şeyi vermez.** Geç ya da bedelle de olsa vermez; tur sorun açıkken biter.
- **Aynı şey iki kez okunursa ya da kaydedilirse sorun çıkmaz.** Tekrar okuma kararı bekletmez, aynı sır ve aynı kayıt bir kez tutulur.
- Okunan bilgi tur bitince atılır, sonraki turlara taşınmaz.
- Kararda "gösterilen turlardan daha eski bir olaya dayanıyor mu" alanı da zorunludur. Evet ise geçmiş okunmadan karar geçmez.
- Zar bonusunu kod hesaplar, model bunun için stat okumak zorunda değildir.
- **Her tur giden az şey vardır:** karakterin adı, yer, kayıtlı kişilerin adı, yakında görünenler, açık kayıtlar ve öğrenilen sırlar. Karakter baygın ya da ölmek üzereyse bu da gider, çünkü ne yapabileceğini değiştirir. **[öneri]**

## Çanta açılır

Ganimet için çanta artık değişebilir. İki tür eşya vardır **[öneri]**:
- **Kurallı eşya:** motorun tanıdığı SRD eşyaları ve para. Listede olmayan reddedilir.
- **Hikâye eşyası:** anahtar, mektup gibi. Adı ve kısa açıklaması vardır, savaş ya da zar etkisi yoktur.

Çantada olmayan eşya kullanılamaz, verilemez, satılamaz. Eşya takma ve kullanma etkileri plan 3'te kalır.

## Hafıza

- **Kritik detaylar her tur, 1. adımda kaydedilir:** söz, ipucu, ölüm, anlaşma, düşmanlık, görev. Her kayıtta tur numarası bulunur. 30. tur beklenmez, çünkü özet çıkarırken de uydurma olabilir. **[öneri]**
- **30 turda bir model sıfırlanır.** **[Cem]** Kısa bir bölüm özeti yazılır, sohbet geçmişi bırakılır. Yeni model bölüm özetlerini, açık kayıtları ve üslup kopmasın diye son 2 turu okur.
- 30 tur dolana kadar o bölümün sohbeti gönderilir. Eskisi gibi son 10 turla sınırlı değildir.
- Özet ile kayıt çelişirse kayıt geçerlidir. Özet hiçbir kaydı değiştiremez.
- Özet alınamazsa oyun durmaz, sohbet biraz uzar ve sonraki turda yeniden denenir.
- Eski turların tam metni diskte kalır, oyuncu okuyabilir.
- **Günlük sekmesi:** oyuncu kritik detayları ve bölüm özetlerini görür, düzeltir, siler. Sırlar burada görünmez. Gizli sırlar yalnızca karar adımına gider; metin adımına ve özete verilmez.

## DeepSeek

- Doğrudan kendi API'si kullanılır. **[Cem]** Adres `https://api.deepseek.com`, model `deepseek-flash`.
- Kurulumda ilk ve seçili gelen seçenektir, yalnızca anahtar istenir. Anthropic ve OpenAI uyumlu seçenekler kalır. **[öneri]**
- Yorum adımında düşünme açık, metin adımında kapalı denenir. Hangisinin iyi olduğuna denemede bakılır. **[öneri]**
- DeepSeek aynı başlayan istekleri ucuza sayar. Değişmeyen kısım başa, güncel durum sona konur.

## Yaklaşımlar

1. **Bugünkü düzen:** tek istek içinde araçlar ve metin karışık. Ucuz ve hazır. Model zar gelmeden sonuç yazabilir.
2. **Ayrı karar ve metin (seçilen):** turda en az iki istek gider, biraz yavaş ve pahalıdır. Metin adımı kaydı bozamaz.
3. **Ayrı bir denetçi model:** metni ikinci bir model okur. Daha pahalı, denetçi de yanılabilir. İleride eklenebilir.

Bilgi için iki yol vardı: her tur tek satırlık güncel durum ya da lazım olunca zorunlu okuma. Cem ikincisini seçti.

## Söz verilmeyenler

- Model metinde ufak bir şey uydurabilir. Bu kayda geçmez ama ekranda görünür. Sıfırlandığı söylenmez.
- Savaş, seviye, dünya haritası ve öğretici bu işin dışında.

## Bitti ölçütü

- Sahte modelle testler: okumadan eşya işlemi reddedilir; olmayan eşya kullanılamaz; başarısız zarda başarı sonucu uygulanmaz; metin adımı kayıt değiştiremez; 31. turda eski sohbet gitmez ama kritik kayıt gider; özet alınamazsa oyun sürer; sırlar günlüğe ve özete girmez.
- DeepSeek ile en az 35 turluk gerçek oyun: 5. turda verilen bir söz 32. turdan sonra doğru hatırlanır, çanta kayıtla aynıdır.
