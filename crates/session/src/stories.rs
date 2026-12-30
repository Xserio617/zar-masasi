//! The stories travellers bring along: who they were, what they want, what
//! they hide, and the quest that comes of it. None says whether it is about a
//! woman or a man, and none names a place, so that they fit every world.

use zar_rules::Class;

use crate::{Lang, party::Story};

const MANNERS_TR: [&str; 12] = [
    "az konuşur, söylediğini tartar, şakayı geç anlar",
    "neşeli ve gevezedir, gerilince şarkı mırıldanır",
    "alaycıdır ama zor anda ilk o koşar",
    "kibar ve resmî konuşur, kaba söze katlanamaz",
    "meraklıdır, her şeye dokunur, durmadan soru sorar",
    "huysuzdur, her şeyden yakınır, yine de yarı yolda bırakmaz",
    "sakindir, öfkelendiğini yalnızca gözleri ele verir",
    "atak ve sabırsızdır, plan dinlemeyi sevmez",
    "batıl inançlıdır, her şeyde bir işaret görür",
    "cömerttir, ekmeğini böler, borcunu hiç unutmaz",
    "kuşkucudur, önce çıkışlara bakar, sonra yüzlere",
    "hayalperesttir, dalar gider, beklenmedik anda çok doğru bir şey söyler",
];

const MANNERS_EN: [&str; 12] = [
    "says little, weighs every word, gets jokes late",
    "cheerful and talkative, hums a tune when nervous",
    "mocks everything but is the first to run and help",
    "speaks politely and formally, cannot stand rudeness",
    "curious, touches everything, never stops asking",
    "grumpy, complains about all of it, yet never leaves anyone behind",
    "calm, only the eyes give away anger",
    "rash and impatient, hates listening to plans",
    "superstitious, sees a sign in everything",
    "generous, shares every loaf, never forgets a debt",
    "wary, looks at the exits first and the faces second",
    "a dreamer who drifts off and then says something strikingly true",
];

pub(crate) fn manners(lang: Lang) -> &'static [&'static str] {
    lang.pick(&MANNERS_TR, &MANNERS_EN)
}

/// One of the two stories of a class.
pub(crate) fn story(lang: Lang, class: Class, which: usize) -> Story {
    let [past, wish, secret, quest] = lang.pick(turkish(class), english(class))[which % 2];
    Story { parts: [past, wish, secret].map(str::to_owned), quest: quest.to_owned() }
}

fn turkish(class: Class) -> [[&'static str; 4]; 2] {
    match class {
        Class::Fighter => [
            [
                "On yıl bir sınır kalesinde nöbet tuttu. Kale bir gecede düştü ve oradan sağ çıkan tek kişi oldu.",
                "Kapıyı düşmana içeriden kimin açtığını öğrenmek istiyor. Elinde yalnızca kırık bir mühür yüzüğü var.",
                "Aslında o gece nöbet yerinde değildi, uyuyakalmıştı. Yüzüğün sahibini bulursa bunu da itiraf etmek zorunda kalacak.",
                "Kırık mührün sahibini bul",
            ],
            [
                "Arenada dövüşerek büyüdü ve halkın gözdesi oldu. Son dövüşünde rakibini öldürmeyi reddetti.",
                "Özgürlüğünü satın aldı ama belgesi hiç imzalanmadı. O imzayı almadan rahat uyuyamıyor.",
                "Canını bağışladığı o rakip, şimdi peşine düşen kelle avcısı. İkisi aynı evde büyüdü.",
                "Kelle avcısıyla yüzleş",
            ],
        ],
        Class::Rogue => [
            [
                "Bir liman çetesinde kilit açarak büyüdü. Çete ona hem ekmek hem ad verdi.",
                "Çeteden ayrılmanın bir bedeli var ve bunu ödemek için tek bir büyük iş arıyor.",
                "Ayrılırken çetenin defterini de aldı. İçinde kimlerin rüşvet yediği yazıyor ve bunun için adam öldürürler.",
                "Çetenin defterini doğru ellere ulaştır",
            ],
            [
                "Bir soylunun evinde hizmetkârdı. Duvarların içindeki geçitleri evin sahiplerinden iyi bilirdi.",
                "O evden alınan tek şeyi arıyor: annesinden kalan gümüş bir madalyon.",
                "Madalyonun içinde bir doğum kaydı saklı. Doğruysa, hizmet ettiği evin gerçek mirasçısı kendisi.",
                "Gümüş madalyonu geri al",
            ],
        ],
        Class::Wizard => [
            [
                "Bir kulede çıraktı. Ustası bir sabah, çayı hâlâ sıcakken ortadan kayboldu.",
                "Ustasının bıraktığı notlar bir haritanın yarısı gibi. Öteki yarısını arıyor.",
                "Ustasını yok eden büyüyü kendi okudu. Yalnızca denemek istemişti ve bunu kimseye söylemedi.",
                "Kayıp ustayı geri getir",
            ],
            [
                "Büyük bir kütüphanede yanmış kitapları onarırdı. Sayfalardan birini okuyunca işinden kovuldu.",
                "Yasaklanan o kitabın kalan sayfalarını topluyor. Şimdiye kadar üçünü buldu.",
                "Sayfalar bir araya geldikçe rüyasında bir ses duyuyor ve ses her gece biraz daha yakından geliyor.",
                "Yasak kitabın son sayfasını bul",
            ],
        ],
        Class::Cleric => [
            [
                "Bir dağ tapınağında hastalara bakardı. Salgın yılında kapıyı kapatmayı reddetti.",
                "Salgının bir hastalık değil, zehirlenmiş bir kuyu olduğuna inanıyor. Bunu kanıtlayacak.",
                "Tapınağın başındaki kişi kuyuyu biliyordu. Ona saygısından sustu ve bu suskunluk yüzünden insanlar öldü.",
                "Zehirlenen kuyunun ardındaki gerçeği ortaya çıkar",
            ],
            [
                "Savaş meydanlarında ölenlerin adlarını yazardı. Defterinde binden fazla ad var.",
                "Defterdeki bir adın sahibi geçen kış bir pazarda görülmüş. Onu arıyor.",
                "O adı mezar taşına kendi eliyle kazımıştı. Gömdüğü kişi kendi kardeşiydi.",
                "Mezarı boş çıkan kardeşi bul",
            ],
        ],
        Class::Barbarian => [
            [
                "Kuzeyde, sürüsünün peşinden göçen bir obada doğdu. Bir kış kurtlar değil, askerler geldi.",
                "Dağılan obasından sağ kalanları arıyor. Her pazarda aynı örgü desenine bakıyor.",
                "Askerlere yolu kendisi göstermişti. Yalnızca ekmek almaya geldiklerini sanıyordu.",
                "Obanın sağ kalanlarını bir araya getir",
            ],
            [
                "Bir madende zincirle çalıştırıldı. Zincirini kırdığı gün yirmi kişiyi daha çıkardı.",
                "Madenin sahibi hâlâ zengin ve hâlâ saygı görüyor. Onunla görülecek bir hesabı var.",
                "Çıkarken kapıyı arkasından kapattı, çünkü tünel çöküyordu. İçeride kalanların sesini hâlâ duyuyor.",
                "Maden sahibinden hesap sor",
            ],
        ],
        Class::Bard => [
            [
                "Gezgin bir tiyatroyla büyüdü. Sahnede kral da oldu, eşek de.",
                "Hiç bitmemiş bir türkünün son dörtlüğünü arıyor. Onu bilen son kişi bir handa ölmüş.",
                "Türkü bir şarkı değil, bir kapının sözü. Tiyatrosu onu yarım söylediği gece yandı.",
                "Türkünün son dörtlüğünü bul",
            ],
            [
                "Bir sarayda çalgıcıydı. Duyduğu her sırrı bir ezgiye gizlerdi.",
                "Saraydan kovulduğunda en iyi dostu içeride kaldı. Ondan bir yıldır haber yok.",
                "Dostunu ele veren kendisiydi; onu korumak için olduğunu söylediler, inandı.",
                "Saraydaki dostu kurtar",
            ],
        ],
        Class::Druid => [
            [
                "Çok yaşlı bir ormanın bekçisiydi. Bir bahar ağaçlar yaprak açmadı.",
                "Ormanı kurutan şeyin izini sürüyor. İz, suyun aktığı yöne gidiyor.",
                "Cebinde o ormanın son tohumunu taşıyor. Tohum her gün biraz daha soğuyor.",
                "Son tohumu dikecek yeri bul",
            ],
            [
                "Kurtların arasında bulunmuş bir çocuktu. Konuşmayı altı yaşında öğrendi.",
                "Onu ormana kimin bıraktığını bilmek istiyor. Elinde yalnızca işlemeli bir battaniye var.",
                "Battaniyedeki işaret bir lanetin işareti. Dolunayda uyumuyor, çünkü rüyasında başkasının ellerini görüyor.",
                "Battaniyedeki işaretin sırrını çöz",
            ],
        ],
        Class::Monk => [
            [
                "Sessizlik yemini edilen bir manastırda yetişti. Yeminini bir çocuğu uyarmak için bozdu.",
                "Manastırdan çalınan taş bir çanı arıyor. Çan çalarsa ne olacağını kimse söylemedi.",
                "Çanı çalan, onu yetiştiren hocası. Giderken yalnızca ona veda etti.",
                "Taş çanı hocadan geri al",
            ],
            [
                "Gençken para için dövüşürdü. Bir gece yumruğu birini uyandırmamak üzere yatırdı.",
                "O kişinin ailesine her yıl gizlice para gönderiyor. Bu yıl para geri döndü.",
                "Aile ortadan kaybolmuş ve evin kapısına kendi adı yazılmış.",
                "Kaybolan aileyi bul",
            ],
        ],
        Class::Paladin => [
            [
                "Bir tarikatın en genç şövalyesiydi. Yeminini bir köprünün üstünde, tek başına durarak kazandı.",
                "Tarikatın kayıp sancağını arıyor. Sancak dönmeden adını anmayacağına ant içti.",
                "Sancağı kaybetmedi, yaktı. Altında işlenen suçu gördüğü gün bunu yapması gerektiğini anladı.",
                "Sancağın altında işlenen suçu açığa çıkar",
            ],
            [
                "Bir idamı durdurdu ve bu yüzden rütbesini aldılar. Kurtardığı kişi suçsuzdu, ya da o öyle sanıyordu.",
                "Kurtardığı kişinin izini sürüyor. Geçtiği her yerde yeni bir ceset var.",
                "Her cesedin yanında kendisine yazılmış bir teşekkür mektubu bulunuyor.",
                "Serbest bıraktığın katili durdur",
            ],
        ],
        Class::Ranger => [
            [
                "Kervanlara dağ geçitlerinde yol gösterirdi. Hiç kervan kaybetmedi, biri dışında.",
                "O kervan sisin içinde, iz bırakmadan yok oldu. Her sonbahar aynı geçide dönüyor.",
                "Geçen sonbahar sisin içinden kervanın çanlarını duydu ve kaçtı.",
                "Sisin yuttuğu kervanı bul",
            ],
            [
                "Bir beyin avcısıydı. Sofraya et, duvara boynuz getirirdi.",
                "Ak bir geyiğin peşinde; onu öldürmek için değil, başkalarından önce bulmak için.",
                "Geyiği yıllar önce bir okla yaraladı. O günden beri aynı yer kendi omzunda sızlıyor.",
                "Ak geyiği avcılardan önce bul",
            ],
        ],
        Class::Sorcerer => [
            [
                "Bir balıkçı köyünde doğdu. Yedi yaşında, ağlarken denizi dondurdu.",
                "Kanındaki gücün nereden geldiğini arıyor. Ninesi ölürken yalnızca bir ada adı söyledi.",
                "Güç büyüdükçe bir şeyleri unutuyor. Annesinin yüzünü artık hatırlamıyor.",
                "Kandaki gücün kaynağına ulaş",
            ],
            [
                "Panayırlarda alev yutar, parayı da güldürerek toplardı. Bir gece alev gerçekten geldi.",
                "O gece yanan çadırlardan sağ çıkan bir çocuk var. Onu bulup özür dilemek istiyor.",
                "Yangını o başlatmadı; birisi onun gücünü uzaktan, bir ip gibi çekti. O kişi hâlâ deniyor.",
                "Gücünü uzaktan çeken kişiyi bul",
            ],
        ],
        Class::Warlock => [
            [
                "Bir gemi kazasından tek başına kurtuldu. Suyun altında üç gün kaldığını kimse anlamıyor.",
                "Kurtulmak için bir söz verdi. Sözün ne olduğunu hatırlamıyor ve öğrenmek istiyor.",
                "Söz şuydu: günü gelince bir dostunu denize verecek. Omzundaki işaret son günlerde ıslak.",
                "Denize verilen sözü boz",
            ],
            [
                "Bir mahkemede kâtipti. Eski bir dosyada, kendi el yazısıyla yazılmış bir sözleşme buldu.",
                "Sözleşmeyi ne zaman imzaladığını bilmiyor. Altında ikinci bir imza daha var ve okunmuyor.",
                "İkinci imza geceleri biraz daha okunur oluyor. İlk harfler, tanıdığı birinin adı.",
                "Sözleşmenin ikinci imzasını sil",
            ],
        ],
        Class::Alchemist => [
            [
                "Bir kasabanın eczacısıydı. Vebayı durduran ilacı o buldu, ama ustası kendi adına yazdı.",
                "O ilacın eksik son sayfasını arıyor; onsuz ilaç birkaç yıl sonra etkisini yitiriyor.",
                "İlacı ilk kez kendi üstünde denedi. O günden beri uyumuyor ve bunu kimseye söylemedi.",
                "İlacın eksik sayfasını bul",
            ],
            [
                "Bir madende patlayıcı hazırlardı. Fitili her zaman kendi yakar, en son kendi çıkardı.",
                "Göçükte kaybolan ustabaşının sağ olduğuna inanıyor; geceleri taşın içinden vurma sesi duymuş.",
                "Göçüğe yol açan karışımı o tartmıştı. Terazinin ayarını birisi bozmuş ama kanıtı yok.",
                "Göçüğün altındaki sesi bul",
            ],
        ],
        Class::Runeblade => [
            [
                "Bir mezar taşı ustasının çırağıydı. Taşa yazdığı bir harf bir gece ışımaya başladı.",
                "Aynı harfi taşıyan altı taş daha olduğunu öğrendi. Hepsini görüp yazıyı tamamlamak istiyor.",
                "Yazının yarısını okudu bile. Bir uyarı değil, bir çağrı; ve o, ilk harfi kendi eliyle yazdı.",
                "Yedi taşın yazısını tamamla",
            ],
            [
                "Bir kılıç ustasının evinde büyüdü. Evin son kılıcı ona kaldı, üstündeki rünler hâlâ sönük.",
                "Kılıcı uyandıracak rünü bilen son kişiyi arıyor.",
                "Kılıç bir kez uyandı ve o gece ev yandı. Bunu yangından sağ çıkan kardeşine hiç anlatmadı.",
                "Kılıcın sönük rünlerini uyandır",
            ],
        ],
        Class::Witch => [
            [
                "Bataklığın kıyısında tek başına yaşardı. Köylüler gündüz ondan kaçar, gece kapısını çalardı.",
                "Kapısına bırakılan bebeği bir aileye verdi. Şimdi büyümüş olmalı; iyi olduğunu görmek istiyor.",
                "Bebeği bırakan, köyün en saygın kişisiydi. Sır karşılığında aldığı yüzüğü hâlâ saklıyor.",
                "Bataklıkta bırakılan çocuğu bul",
            ],
            [
                "Üç kız kardeşin en küçüğü gibi büyütüldü, ama ablaları olan cadılarla kan bağı yoktu.",
                "Ablaları bir gecede ortadan kayboldu. Geride üç fincan bıraktılar, biri hâlâ sıcaktı.",
                "Üçüncü fincan onundu. Çayı içmedi, çünkü ne olacağını biliyordu ve onları uyarmadı.",
                "Kayıp iki cadının izini sür",
            ],
        ],
        Class::Shieldbearer => [
            [
                "Bir kervanın önünde yürür, ilk taşı, ilk oku kalkanıyla karşılardı.",
                "Son kervandan geriye bir isim listesi kaldı. Her birinin evine gidip haber vermek istiyor.",
                "Listede olmayan biri daha vardı: kaçak bir yolcu. Onu kendisi saklamıştı ve saldıranlar onu arıyordu.",
                "Kervandaki son ismin evini bul",
            ],
            [
                "Bir kraliçenin kalkanıydı. On iki yıl boyunca hep bir adım önünde durdu.",
                "Kraliçenin mührünü taşıyan bir mektup aldı. Oysa kraliçeyi kendi elleriyle gömmüştü.",
                "Gömdüğü tabut hafifti. O gün bunu fark etti ve sustu, çünkü biri ona susmasını emretti.",
                "Kraliçenin mektubunu kimin yazdığını öğren",
            ],
        ],
    }
}

fn english(class: Class) -> [[&'static str; 4]; 2] {
    match class {
        Class::Fighter => [
            [
                "They stood guard in a border fort for ten years. It fell in a single night, and nobody else got out alive.",
                "They want to know who opened the gate from the inside. All they have is a broken signet ring.",
                "They were not at their post that night but asleep. Whoever finds the owner of the ring will hear that as well.",
                "Find the owner of the broken seal",
            ],
            [
                "They grew up fighting in an arena and became its darling. In their last fight they refused to kill.",
                "They bought their freedom, but the paper was never signed. They do not sleep well without that name on it.",
                "The opponent they spared is the bounty hunter now after them. The two grew up in the same house.",
                "Face the bounty hunter",
            ],
        ],
        Class::Rogue => [
            [
                "They grew up opening locks for a harbour gang. It gave them bread and a name.",
                "Leaving the gang has its price, and they are looking for one big job to pay it.",
                "They took the gang's ledger along. It says who takes bribes, and people would kill for it.",
                "Bring the gang's ledger into the right hands",
            ],
            [
                "They were a servant in a noble house and knew the passages in its walls better than its owners.",
                "They are after the one thing that was taken from them there: their mother's silver locket.",
                "The locket hides a record of birth. If it is true, they are the rightful heir of that house.",
                "Get the silver locket back",
            ],
        ],
        Class::Wizard => [
            [
                "They were an apprentice in a tower. One morning their master was gone, with the tea still warm.",
                "The notes left behind look like one half of a map. They are looking for the other.",
                "They read the spell that took their master away. They only wanted to try it, and have told nobody.",
                "Bring the lost master back",
            ],
            [
                "They mended burnt books in a great library, until they read one of the pages and were thrown out.",
                "They gather what is left of that forbidden book. So far they have three pages.",
                "The more pages come together, the clearer a voice speaks in their dreams. It is closer every night.",
                "Find the last page of the forbidden book",
            ],
        ],
        Class::Cleric => [
            [
                "They nursed the sick in a mountain temple and refused to close its doors in the year of the plague.",
                "They believe it was no plague but a poisoned well, and they mean to prove it.",
                "The head of the temple knew about the well. They kept silent out of respect, and people died of it.",
                "Bring the truth about the poisoned well to light",
            ],
            [
                "They wrote down the names of the dead on battlefields. There are more than a thousand in their book.",
                "Somebody whose name is in that book was seen on a market last winter. They are looking for them.",
                "They carved that name into the gravestone with their own hands. It was their sibling they buried.",
                "Find the sibling whose grave is empty",
            ],
        ],
        Class::Barbarian => [
            [
                "They were born in the north, in a clan that followed its herd. One winter it was not wolves that came but soldiers.",
                "They search for the survivors of the clan and look for the same woven pattern on every market.",
                "It was they who showed the soldiers the way. They thought the strangers came for bread.",
                "Bring the survivors of the clan together",
            ],
            [
                "They worked in a mine in chains. The day they broke theirs, they brought twenty others out.",
                "The owner of the mine is still rich and still respected. There is a score to settle.",
                "They shut the door behind them because the tunnel was coming down. They still hear those who were inside.",
                "Call the mine owner to account",
            ],
        ],
        Class::Bard => [
            [
                "They grew up with a travelling theatre and have been a king on stage as well as a donkey.",
                "They look for the last verse of a song that was never finished. The last to know it died in an inn.",
                "It is no song but the word to a door. Their theatre burnt down the night they sang half of it.",
                "Find the last verse of the song",
            ],
            [
                "They played at a court and hid every secret they heard in a tune.",
                "When they were thrown out, their best friend stayed behind. There has been no word for a year.",
                "It was they who gave the friend away. They were told it was for protection, and believed it.",
                "Free the friend at court",
            ],
        ],
        Class::Druid => [
            [
                "They watched over a very old forest. One spring its trees had no leaves.",
                "They follow the trail of whatever dries the forest out. It leads where the water flows.",
                "They carry the last seed of that forest in a pocket. It gets a little colder every day.",
                "Find the place to plant the last seed",
            ],
            [
                "They were a child found among wolves and learned to speak at six.",
                "They want to know who left them in the forest. All they have is an embroidered blanket.",
                "The sign on the blanket is that of a curse. They do not sleep at full moon, for they dream of somebody else's hands.",
                "Solve the riddle of the sign on the blanket",
            ],
        ],
        Class::Monk => [
            [
                "They were raised in a monastery sworn to silence and broke the vow to warn a child.",
                "They look for a stone bell that was stolen from there. Nobody would say what happens when it rings.",
                "The thief is the teacher who raised them, and who said goodbye to nobody else.",
                "Get the stone bell back from the teacher",
            ],
            [
                "They used to fight for money. One night their fist put somebody down who never woke up.",
                "They send money to that family every year in secret. This year it came back.",
                "The family is gone, and somebody has written their own name on the door of the house.",
                "Find the missing family",
            ],
        ],
        Class::Paladin => [
            [
                "They were the youngest knight of an order and earned their oath standing alone on a bridge.",
                "They look for the lost banner of the order and have sworn not to speak its name until it returns.",
                "The banner was not lost. They burnt it, on the day they saw the crime committed under it.",
                "Expose the crime committed under the banner",
            ],
            [
                "They stopped an execution and lost their rank for it. The one they saved was innocent, or so they thought.",
                "They follow the one they saved. There is another body wherever that trail leads.",
                "Next to every body lies a letter of thanks, addressed to them.",
                "Stop the killer they set free",
            ],
        ],
        Class::Ranger => [
            [
                "They led caravans over mountain passes and never lost one, except once.",
                "That caravan vanished in the fog without a trace. They go back to the same pass every autumn.",
                "Last autumn they heard the bells of the caravan in the fog, and ran.",
                "Find the caravan the fog swallowed",
            ],
            [
                "They hunted for a lord and brought meat to the table and antlers to the wall.",
                "They are after a white stag, not to kill it but to find it before others do.",
                "They wounded the stag with an arrow years ago. Their own shoulder has ached in the same spot ever since.",
                "Find the white stag before the hunters do",
            ],
        ],
        Class::Sorcerer => [
            [
                "They were born in a fishing village. At seven they cried and the sea froze over.",
                "They want to know where the power in their blood comes from. Their dying grandmother only named an island.",
                "The more it grows, the more they forget. They no longer remember their mother's face.",
                "Reach the source of the power in the blood",
            ],
            [
                "They swallowed fire at fairs and laughed the coins out of people. One night the fire was real.",
                "A child came out of the burning tents alive. They want to find that child and say sorry.",
                "They did not start the fire. Somebody pulled at their power from afar, like a rope, and still tries to.",
                "Find whoever pulls at the power from afar",
            ],
        ],
        Class::Warlock => [
            [
                "They alone survived a shipwreck. Nobody understands how they were under water for three days.",
                "They made a promise to be saved. They do not remember what it was and want to find out.",
                "The promise was to give a friend to the sea when the day comes. The mark on their shoulder has been wet lately.",
                "Break the promise made to the sea",
            ],
            [
                "They were a clerk at a court and found a contract in an old file, written in their own hand.",
                "They do not know when they signed it. There is a second signature below that nobody can read.",
                "At night the second signature gets a little clearer. It begins like the name of somebody they know.",
                "Erase the second signature on the contract",
            ],
        ],
        Class::Alchemist => [
            [
                "They were a town's apothecary. They found the cure that stopped a plague, and their master signed it.",
                "They are looking for the missing last page of that cure. Without it, it stops working after a few years.",
                "They tried the cure on themselves first. They have not slept since, and have told nobody.",
                "Find the missing page of the cure",
            ],
            [
                "They mixed blasting powder in a mine, always lit the fuse themselves and always came out last.",
                "They believe the foreman lost in the cave-in is alive. At night they heard knocking inside the rock.",
                "They weighed the powder that brought the roof down. Somebody had tampered with the scales, but there is no proof.",
                "Find the knocking below the cave-in",
            ],
        ],
        Class::Runeblade => [
            [
                "They were apprenticed to a carver of gravestones. One night a letter they had cut began to glow.",
                "They learned of six more stones with that letter. They want to see them all and complete the writing.",
                "They have already read half of it. It is not a warning but a summons, and they cut the first letter themselves.",
                "Complete the writing on the seven stones",
            ],
            [
                "They grew up in the house of a swordsmith. The last blade of that house is theirs, its runes still dark.",
                "They are looking for the last person who knows the rune that wakes it.",
                "The blade woke once, and that night the house burned. They never told the sibling who got out alive.",
                "Wake the dark runes of the blade",
            ],
        ],
        Class::Witch => [
            [
                "They lived alone at the edge of a swamp. Villagers shunned them by day and knocked on their door by night.",
                "They found a home for a baby left at that door. It must be grown now, and they want to see that all is well.",
                "The one who left the baby was the most respected person in the village. They still keep the ring that bought their silence.",
                "Find the child left at the swamp",
            ],
            [
                "They were raised as the youngest of three by two witches who were no kin of theirs.",
                "The two were gone overnight. They left three cups behind, and one was still warm.",
                "The third cup was theirs. They did not drink, because they knew what would happen, and they gave no warning.",
                "Follow the trail of the two lost witches",
            ],
        ],
        Class::Shieldbearer => [
            [
                "They walked ahead of a caravan and met the first stone and the first arrow with their shield.",
                "All that is left of the last caravan is a list of names. They want to bring the news to every home on it.",
                "Somebody was not on the list: a stowaway. They had hidden that person themselves, and the attackers came for exactly that one.",
                "Find the home of the last name on the list",
            ],
            [
                "They were the shield of a queen and stood one step ahead of her for twelve years.",
                "A letter came with the queen's seal. Yet they had buried her with their own hands.",
                "The coffin they buried was light. They noticed that day and said nothing, because somebody ordered them not to.",
                "Learn who wrote the queen's letter",
            ],
        ],
    }
}
