//! The tools the DM has, described in the language of the game. Their names and
//! fixed values are the same in both.

use serde_json::{Value, json};
use zar_ai::ToolSpec;
use zar_rules::{Class, ItemIcon, ItemKind, Monster, Species};

use crate::{
    Ground, Lang, Object,
    map::{MAX_HEIGHT, MAX_WIDTH},
    words::say,
};

fn text() -> Value {
    json!({"type": "string"})
}

fn number() -> Value {
    json!({"type": "integer"})
}

fn when() -> Value {
    json!({"type": "string", "enum": ["always", "success", "failure"]})
}

fn object(properties: Value, optional: &[&str]) -> Value {
    let required: Vec<&String> =
        properties.as_object().unwrap().keys().filter(|k| !optional.contains(&k.as_str())).collect();
    json!({"type": "object", "properties": properties, "required": required, "additionalProperties": false})
}

fn list(items: Value) -> Value {
    json!({"type": "array", "items": items})
}

fn about(mut schema: Value, description: &str) -> Value {
    schema["description"] = description.into();
    schema
}

fn tool(name: &str, description: &str, properties: Value) -> ToolSpec {
    ToolSpec {
        name: name.to_owned(),
        description: description.to_owned(),
        input_schema: object(
            properties,
            &[
                "query", "check", "outcome", "species", "class", "past", "wish", "secret", "quest", "adult",
                "tie",
            ],
        ),
    }
}

/// Every tool the DM has. There is none that takes a roll or a hit point total.
pub(crate) fn all(lang: Lang) -> Vec<ToolSpec> {
    let mut effects = effects(lang);
    effects.extend(map_effects(lang));
    for t in &mut effects {
        t.input_schema["properties"]["when"] = when();
        t.input_schema["required"].as_array_mut().unwrap().push("when".into());
    }
    let read = tool(
        "read",
        lang.pick(
            "Bir şeye dayanmadan ya da onu değiştirmeden önce ona bak. `query`, kişinin adı ya da geçmişte aranacak \
             kelimelerdir.",
            "Look something up before you rely on it or change it. query is the name of the person, or the words to \
             look for in the past.",
        ),
        json!({"topic": {"type": "string", "enum": ["bag", "character", "map", "person", "past"]}, "query": text()}),
    );
    std::iter::once(read).chain(effects).chain([resolve(lang)]).collect()
}

fn effects(lang: Lang) -> Vec<ToolSpec> {
    let dice = || {
        json!({
            "reason": about(text(), lang.pick("Kısaca sebebi, Türkçe", "Short cause, in English")),
            "count": {"type": "integer", "minimum": 1, "maximum": 4},
            "sides": {"type": "integer", "enum": [4, 6, 8, 10, 12]}
        })
    };
    let kinds = ItemKind::ALL.map(ItemKind::name).to_vec();
    let icons: Vec<_> = ItemIcon::ALL.iter().map(|i| i.name()).collect();
    let count = json!({"type": "integer", "minimum": 1});
    vec![
        tool(
            "damage",
            lang.pick(
                "Oyuncunun karakterini bir kaza yaralasın: düşme, ateş, tuzak gibi. Zarları oyun atar. Çoğunda 1d4 yeter; \
                 `count` çarpı `sides`, en yüksek canının üçte birini (en az 4) aşamaz.",
                "A mishap hurts the player character, such as a fall, fire or a trap. The game rolls the dice. 1d4 is enough \
                 for most; count times sides may not exceed a third of their maximum hit points (at least 4).",
            ),
            dice(),
        ),
        tool(
            "heal",
            lang.pick(
                "Oyuncunun karakterini iyileştir. `count` çarpı `sides`, seviyesinin 10 katını aşamaz.",
                "Heal the player character. count times sides may not exceed 10 times their level.",
            ),
            dice(),
        ),
        tool(
            "start_fight",
            lang.pick(
                "Silahlar çekildiğinde dövüşü başlat. Program düşmanları haritaya koyar, dövüşü oyuncuyla tur tur oynar \
                 ve sana sonucunu bildirir. Yoldaşları varsa yanında dövüşür. Az ve zayıf düşman seç; ilk seviyede \
                 tek başınaysa tek düşman yeter, yoldaşları varsa ölçü onların bölümünde yazar. `kind`, kurallar \
                 bakımından en yakın olanıdır; `name` oyuncunun gördüğü addır, kayıtlı biriyse kayıttaki adı.",
                "Start a fight when weapons are drawn. The program puts the foes on the map, plays the fight with the \
                 player round by round and tells you how it ended. Companions fight at the \
                 character's side. Choose few and weak foes; at the first level one is enough for somebody alone; with \
                 companions, their section gives the measure. kind is the closest one the rules know; name is what the player reads, for somebody on record \
                 the name there.",
            ),
            json!({"foes": list(object(json!({
                "name": text(),
                "kind": {"type": "string", "enum": Monster::ALL.iter().map(|m| m.name()).collect::<Vec<_>>()}
            }), &[]))}),
        ),
        tool(
            "rest",
            lang.pick(
                "Karakter dinlenir ve can kazanır. Kısa dinlenme sakin bir saattir; uzun dinlenme, güvenli bir yerde \
                 geçen bütün bir gecedir ve her şeyi yeniler.",
                "The character rests and recovers. A short rest is a quiet hour; a long one is a whole night in a safe \
                 place and restores everything.",
            ),
            json!({"long": {"type": "boolean"}}),
        ),
        tool(
            "upsert_npc",
            lang.pick(
                "Adı olan bir kişiyi kaydet ya da güncelle: yeri, tavrı, hakkında bir not. Oyuncu bütün alanları \
                 görür, gizli bilgileri `record_secret` ile kaydet.",
                "Save or update a named person. The player sees every field, so put hidden facts in record_secret.",
            ),
            json!({"name": text(), "place": text(), "attitude": text(), "note": text(),
                   "alive": {"type": "boolean"},
                   "adult": {"type": "boolean"},
                   "tie": about(json!({"type": "string", "enum": ["stranger", "family", "friend", "enemy"]}), lang.pick(
                       "Karakterin nesi, yalnız ilk kayıtta ve onu eskiden tanıyorsa",
                       "What they are to the character, only when first saved and only if they knew them before",
                   ))}),
        ),
        tool(
            "feel",
            lang.pick(
                "Kayıtlı birinin karaktere karşı hissi, karakterin yaptığı ya da söylediği bir şey yüzünden değiştiğinde. \
                 Kişi başına turda en çok bir kez; sayıları program tutar. `little` hoş ya da kaba bir söz, `clear` gerçek \
                 bir yardım ya da hakaret, `deep` kurtarılan bir can ya da ihanettir.",
                "When something the character did or said changes how somebody on record feels about them. Once per person \
                 and turn at most; the program keeps the numbers. little is a kind or rude word, clear is real help or a \
                 real insult, deep is a life saved or a betrayal.",
            ),
            json!({
                "name": text(),
                "way": {"type": "string", "enum": ["closer", "apart"]},
                "strength": {"type": "string", "enum": ["little", "clear", "deep"]},
                "reason": about(text(), lang.pick("Neden, birkaç kelimeyle; oyuncu görür", "Why, in a few words; the player sees it"))
            }),
        ),
        tool(
            "romance",
            lang.pick(
                "İki yetişkin sevgili olduğunda ya da ayrıldığında. Yalnız oyuncu bunu açıkça istediyse ve öteki de istiyorsa.",
                "When two adults become a couple, or part. Only if the player has clearly said so and the other wants it too.",
            ),
            json!({"name": text(), "begins": {"type": "boolean"}}),
        ),
        tool(
            "join_party",
            lang.pick(
                "Kayıtlı bir kişi, karakterin yoldaşı olmayı kabul ettiğinde: bundan sonra onunla gezer ve yanında \
                 dövüşür. Yoldaş olabilecek yolcular listesindeki biri için yalnızca `name` yeter, hikâyesi hazırdır. \
                 Başka biri için bütün alanları doldur.",
                "When somebody on record agrees to become a companion of the character: from now on they travel along \
                 and fight at their side. For one of the travellers who might come along, name is enough; their story \
                 is ready. For anybody else fill in every field.",
            ),
            join(lang),
        ),
        tool(
            "leave_party",
            lang.pick("Bir yoldaş ayrıldığında ya da gönderildiğinde.", "When a companion leaves or is sent away."),
            json!({"name": text()}),
        ),
        tool(
            "tell_story",
            lang.pick(
                "Bir yoldaş, kayıtta `HENÜZ ANLATMADI` diye duran şeyi karaktere anlatsın. Sakin bir anda, bir ateş \
                 başında ya da oyuncu sorduğunda; turda en çok bir kez.",
                "Let a companion tell the character what the record marks as NOT TOLD YET: in a quiet moment, by a fire \
                 or when the player asks, once per turn at most.",
            ),
            json!({"name": text()}),
        ),
        tool(
            "set_scene",
            lang.pick(
                "Karakterin şimdi nerede olduğunu kaydet. Oyuncu bunu görür. Haritası olan yerler listesindeki bir \
                 yer, `title` o adla harfi harfine aynıysa haritasını kendiliğinden geri alır.",
                "Record where the character now is. The player sees it. A place on the list of places that have a map \
                 gets its map back by itself when title is that name, word for word.",
            ),
            json!({
                "title": text(),
                "description": text(),
                "way": about(text(), lang.pick(
                    "Oraya nasıl gittikleri: bir iki cümle, oyuncuya sen diye, adını söylemeden, şimdiki zamanda. \
                     Oyuncu bunu harita değişirken okur",
                    "One or two sentences told to the player as you, never by name, in the present tense: how they \
                     get there. They read it while the map changes",
                )),
                "with": about(list(text()), lang.pick("Onunla gelenlerin adları", "Who comes along, by name"))
            }),
        ),
        tool(
            "record_secret",
            lang.pick(
                "Yalnız senin bildiğin gizli bir bilgiyi kaydet ki sonra kendinle çelişmeyesin.",
                "Save a hidden fact only you know, so that you stay consistent later.",
            ),
            json!({"text": text()}),
        ),
        tool(
            "reveal_secret",
            lang.pick(
                "Gizli bir bilgiyi oyuncunun öğrendiğini işaretle. Metni oyuncunun notlarında görünür.",
                "Mark a hidden fact as learned by the player. Its text then appears in the player's notes.",
            ),
            json!({"id": number()}),
        ),
        tool(
            "give_item",
            lang.pick(
                "Kuralların tanıdığı bir eşyayı karakterin çantasına koy; ganimet ya da ödeme gibi.",
                "Put an item the rules know into the character's bag, such as loot or payment.",
            ),
            json!({"item": {"type": "string", "enum": kinds}, "count": count}),
        ),
        tool(
            "give_story_item",
            lang.pick(
                "Çantaya başka herhangi bir şey koy; anahtar ya da mektup gibi. Kurallara etkisi yoktur. Notu oyuncu \
                 görür. `icon` ona en çok benzeyen resimdir; `bundle` her şeye uyar.",
                "Put any other thing into the bag, such as a key or a letter. It has no effect on the rules. The \
                 player sees the note. icon is the drawing that fits it best; bundle fits anything.",
            ),
            json!({"name": text(), "note": text(), "icon": {"type": "string", "enum": icons}}),
        ),
        tool(
            "take_item",
            lang.pick(
                "Tükenen, verilen, satılan ya da kaybolan bir şeyi çantadan çıkar. Çantada nasıl yazıyorsa öyle adlandır.",
                "Take something out of the bag because it was used up, given away, sold or lost. Name it as the bag \
                 does.",
            ),
            json!({"item": text(), "count": count}),
        ),
        tool(
            "remember",
            lang.pick(
                "Çok sonra da geçerli olması gereken bir şeyi kaydet: bir söz, karakterin bulduğu bir ipucu, bir ölüm, \
                 bir anlaşma, yeni bir düşman, bir görev. İsimlerle, tek kısa cümle. Görev ise birkaç kelimeyle hedefi \
                 söyler, başlık gibi: Kayıp gemiyi bul. Oyuncu bunu görür, gizli bilgiler `record_secret` içindir.",
                "Record something that must still be true much later: a promise, a clue the character found, a death, a \
                 deal, a new enemy, a quest. One short sentence with names. A quest is worded as its goal in a few words, \
                 like a title: Find the lost ship. The player sees it, so hidden facts belong in record_secret.",
            ),
            json!({"kind": {"type": "string",
                        "enum": ["promise", "clue", "death", "deal", "enemy", "quest", "other"]},
                   "text": text()}),
        ),
        tool(
            "settle",
            lang.pick(
                "Sona eren bir kaydı kapat; tutulan bir söz ya da biten bir görev gibi.",
                "Close a record that is over, such as a promise kept or a quest finished.",
            ),
            json!({"id": number(), "achieved": about(json!({"type": "boolean"}), lang.pick(
                "Karakterin istediği gibi mi bitti. Program bunu ödüllendirir",
                "Whether it ended the way the character wanted. The program rewards that",
            ))}),
        ),
    ]
}

fn join(lang: Lang) -> Value {
    let said = |tr, en| about(text(), lang.pick(tr, en));
    json!({
        "name": text(),
        "species": {"type": "string", "enum": Species::ALL.map(|s| format!("{s:?}"))},
        "class": {"type": "string", "enum": Class::ALL.map(|c| format!("{c:?}"))},
        "past": said("Eskiden kimdi, bir iki cümle", "Who they were, one or two sentences"),
        "wish": said("Neyin peşinde, bir iki cümle", "What they are after, one or two sentences"),
        "secret": said("Sakladığı şey, bir iki cümle", "What they keep to themselves, one or two sentences"),
        "quest": said("Bundan doğan görev, birkaç kelimeyle", "The quest that follows from it, in a few words")
    })
}

fn map_effects(lang: Lang) -> [ToolSpec; 2] {
    let grounds: Vec<&str> = Ground::ALL.iter().map(|g| g.name()).collect();
    let textures: Vec<&str> = grounds.iter().copied().chain(Object::ALL.iter().map(|o| o.name())).collect();
    let areas = |texture: Value| {
        list(object(
            json!({"texture": texture, "x": number(), "y": number(), "width": number(), "height": number()}),
            &[],
        ))
    };
    let draw = say!(
        lang,
        "Karakterin bulunduğu yeri, bir kenarı 5 ayak olan karelerden bir ızgara olarak çiz; eski haritanın yerine \
         geçer. En çok {MAX_WIDTH} kare en, {MAX_HEIGHT} kare boy. `x` 0'dan sağa, `y` 0'dan aşağıya artar. Önce \
         `ground` bütün haritayı kaplar, sonra `areas` sırayla dikdörtgen olarak boyanır, sonraki öncekinin üstüne \
         gelir. Zemin ya da duvar boyamak oradakini siler; kapı, masa, ağaç gibi nesneler altlarındaki zeminin üstüne \
         konur. Duvarlar bir kare kalınlığındadır ve bir kapı ister, kapı duvarın üstüne konur. Kişilere ve oyuncuya \
         üstünde yürünebilen boş bir kare gerekir: duvar, su, lav, uçurum ya da büyük nesne olmaz. Oyuncu yalnızca \
         karakterin görüş hattındakileri görür.",
        "Draw the place the character is in as a grid of square tiles, 5 feet each, replacing the old map. \
         At most {MAX_WIDTH} wide and {MAX_HEIGHT} high; x grows to the right from 0 and y grows down from \
         0. ground fills the whole map, then areas are painted in order as rectangles, later ones on top. \
         Painting a floor or wall clears what stood there; objects such as a door, table or tree are put on \
         the floor below them. Walls are one tile thick and need a door, put on the wall. People and the \
         player need a free tile that can be walked on: not a wall, water, lava, chasm or large object. The \
         player sees only what is in the character's line of sight."
    );
    [
        tool(
            "draw_map",
            &draw,
            json!({
                "name": text(),
                "width": number(), "height": number(),
                "ground": {"type": "string", "enum": grounds},
                "areas": areas(json!({"type": "string", "enum": textures})),
                "player": object(json!({"x": number(), "y": number()}), &[]),
                "people": list(object(json!({"name": text(), "x": number(), "y": number()}), &[]))
            }),
        ),
        tool(
            "paint_map",
            lang.pick(
                "Şu anki haritanın karelerini değiştir; kilidi açılan bir kapı ya da yıkılan bir duvar gibi. Zemini \
                 yeniden boyamak üstündeki nesneyi kaldırır.",
                "Change tiles of the current map, for example when a door is unlocked or a wall falls. Painting the \
                 floor again removes an object.",
            ),
            json!({"areas": areas(about(
                text(),
                lang.pick("`draw_map` dokularından biri", "One of the textures of draw_map"),
            ))}),
        ),
    ]
}

fn resolve(lang: Lang) -> ToolSpec {
    let check = json!({
        "lead": about(text(), lang.pick(
            "Karakterin işe nasıl giriştiği: canlı tek bir cümle, oyuncuya sen diye, adını söylemeden, şimdiki zamanda. \
             Oyuncu bunu zar düşmeden okur, o yüzden ucu açık biter",
            "One vivid sentence told to the player as you, never by name, in the present tense: how they set about it. \
             They read it before the die falls, so it ends open",
        )),
        "reason": about(text(), lang.pick("Ne için zar atıldığı, kısaca, Türkçe", "What is rolled for, short, in English")),
        "ability": {"type": "string", "enum": ["str", "dex", "con", "int", "wis", "cha"]},
        "skill": {"type": "string", "enum": ["acrobatics", "animal_handling", "arcana", "athletics",
            "deception", "history", "insight", "intimidation", "investigation", "medicine", "nature",
            "perception", "performance", "persuasion", "religion", "sleight_of_hand", "stealth", "survival"]},
        "difficulty": about(json!({"type": "string", "enum": ["easy", "normal", "hard", "very_hard"]}), lang.pick(
            "Hikâye daha fazlası için açık bir sebep vermedikçe `normal`; sebep, usta işi bir kilit ya da tetikte duran \
             eğitimli bir muhafız olabilir",
            "normal unless the story gives a clear reason for more, such as a master's lock or a trained guard on the \
             alert",
        )),
        "mode": {"type": "string", "enum": ["normal", "advantage", "disadvantage"]},
        "success": about(text(), lang.pick("Zar tutarsa ne olur", "What happens if the roll succeeds")),
        "failure": about(text(), lang.pick(
            "Onu ne durdurur ve bu neye mal olur. İstediğini elde edemez",
            "What stops them and what it costs. They do not get what they tried for",
        ))
    });
    let moves = object(
        json!({
            "who": text(),
            "to": about(text(), lang.pick(
                "Yanına gittiği kişinin adı, ya da haritadaki bir doku, örneğin `door` ya da `campfire`, ya da haritadan \
                 ayrılıyorsa `away`",
                "The person they walk up to by name, or a texture on the map such as door or campfire, or away when \
                 they leave the map",
            )),
            "when": when()
        }),
        &[],
    );
    tool(
        "resolve",
        lang.pick(
            "Bu adımı bitir. Yoklama varsa program zarı atar, sıraya koyduklarını yerine getirir, anlatıcı da anlatır.",
            "End this step. The program rolls the check if there is one, carries out what you queued, and the narrator \
             tells it.",
        ),
        json!({
            "attempt": about(text(), lang.pick(
                "Anladığın kadarıyla karakterin ne yapmaya çalıştığı",
                "What the character tries, as you understood it",
            )),
            "uses_items": about(json!({"type": "boolean"}), lang.pick(
                "Oyuncunun metninde karakterin taşıdığı, giydiği, çektiği, verdiği ya da ödediği bir şey var mı",
                "Whether the player's text involves anything they carry, wear, draw, hand over or pay",
            )),
            "items": about(list(text()), lang.pick(
                "Kullanılan eşyalar, çantada yazdığı gibi. Yoksa boş",
                "The items used, named as in the bag. Empty when there are none",
            )),
            "people": about(list(text()), lang.pick(
                "Kayıtlı kişilerden olaya karışan ya da sözü geçen herkes. Kimse yoksa boş",
                "Everyone on record who takes part or is spoken about. Empty when there is nobody",
            )),
            "present": about(list(text()), lang.pick(
                "Bunlardan karakterin yanında olup bir şey yapan, konuşan ya da kendisiyle konuşulanlar. Başka yerdeki \
                 biri asla yazılmaz",
                "Those of them who are with the character and act, speak or are spoken to. Never someone who is \
                 elsewhere",
            )),
            "moves": about(list(moves), lang.pick(
                "Haritada yer değiştiren herkes, sırayla; oyuncunun karakteri de. Herkes yerinde kalıyorsa boş",
                "Everyone who changes position on the map, the player's character as well, in order. Empty when all \
                 stay where they are",
            )),
            "relies_on_past": about(json!({"type": "boolean"}), lang.pick(
                "Bu karar, sana gösterilen turlardan daha eski bir olaya ya da söze dayanıyor mu",
                "Whether this leans on an event or a promise from before the turns you were shown",
            )),
            "check": about(object(check, &["skill"]), lang.pick(
                "Yalnızca sonuç belirsizse. Uyan bir beceri varsa mutlaka ekle",
                "Only when the outcome is uncertain. Add the skill whenever one fits",
            )),
            "outcome": about(text(), lang.pick(
                "Zar ne derse desin olacak olan. Yoklama yoksa zorunludur",
                "What happens whatever the dice say. Required when there is no check",
            ))
        }),
    )
}
