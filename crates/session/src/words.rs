//! Speaking to the model in the language of the game. Names the program works
//! with, such as those of tools and tiles, stay as they are; next to them stand
//! the words the interface uses for them.

use zar_rules::{Class, Monster, RuleError, Skill, Species};

use crate::{FactKind, Lang, state::same_name};

/// Fills in one of two texts, Turkish first.
macro_rules! say {
    ($lang:expr, $tr:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        match $lang {
            $crate::Lang::Tr => format!($tr $(, $arg)*),
            $crate::Lang::En => format!($en $(, $arg)*),
        }
    };
}
pub(crate) use say;

impl Lang {
    pub(crate) fn pick<T>(self, tr: T, en: T) -> T {
        match self {
            Self::Tr => tr,
            Self::En => en,
        }
    }
}

/// The interface's word for an item, tile or skill the program knows.
fn turkish(name: &str) -> Option<&'static str> {
    Some(match name {
        "chain_mail" => "Zincir zırh",
        "greatsword" => "Büyük kılıç",
        "flail" => "Zincirli topuz",
        "javelin" => "Cirit",
        "dungeoneers_pack" => "Zindancı çantası",
        "gold" => "Altın",
        "leather_armor" => "Deri zırh",
        "chain_shirt" => "Zincir gömlek",
        "robe" => "Cübbe",
        "shield" => "Kalkan",
        "shortsword" => "Kısa kılıç",
        "dagger" => "Hançer",
        "shortbow" => "Kısa yay",
        "arrows" => "Ok",
        "quarterstaff" => "Asa",
        "mace" => "Topuz",
        "thieves_tools" => "Hırsız aletleri",
        "holy_symbol" => "Kutsal sembol",
        "spellbook" => "Büyü kitabı",
        "burglars_pack" => "Soyguncu çantası",
        "scholars_pack" => "Bilgin çantası",
        "priests_pack" => "Rahip çantası",
        "greataxe" => "Büyük balta",
        "handaxe" => "El baltası",
        "spear" => "Mızrak",
        "sickle" => "Orak",
        "longsword" => "Uzun kılıç",
        "scimitar" => "Pala",
        "longbow" => "Uzun yay",
        "studded_leather" => "Çivili deri zırh",
        "explorers_pack" => "Kaşif çantası",
        "entertainers_pack" => "Gösterici çantası",
        "instrument" => "Lavta",
        "herbalism_kit" => "Şifalı ot takımı",
        "crystal" => "Kristal",
        "orb" => "Küre",
        "occult_book" => "Gizem kitabı",
        "mistletoe" => "Ökse otu",
        "grass" => "Çim",
        "dirt" => "Toprak",
        "sand" => "Kum",
        "snow" => "Kar",
        "swamp" => "Bataklık",
        "cobblestone" => "Arnavut kaldırımı",
        "stone_floor" => "Taş zemin",
        "castle_floor" => "Kale zemini",
        "cave_floor" => "Mağara zemini",
        "wood_floor" => "Ahşap zemin",
        "parquet" => "Parke",
        "carpet" => "Halı",
        "water" => "Su",
        "lava" => "Lav",
        "chasm" => "Uçurum",
        "wood_wall" => "Ahşap duvar",
        "stone_wall" => "Taş duvar",
        "castle_wall" => "Kale duvarı",
        "cave_wall" => "Kaya duvar",
        "door" => "Kapı",
        "locked_door" => "Kilitli kapı",
        "stairs" => "Merdiven",
        "tree" => "Ağaç",
        "bush" => "Çalı",
        "rock" => "Kaya",
        "rubble" => "Moloz",
        "table" => "Masa",
        "chair" => "Sandalye",
        "bed" => "Yatak",
        "chest" => "Sandık",
        "barrel" => "Fıçı",
        "crate" => "Kasa",
        "bookshelf" => "Kitaplık",
        "fireplace" => "Şömine",
        "campfire" => "Kamp ateşi",
        "well" => "Kuyu",
        "statue" => "Heykel",
        "altar" => "Sunak",
        "lantern" => "Fener",
        "tent" => "Çadır",
        "trapdoor" => "Yer kapağı",
        _ => return None,
    })
}

/// What the narrator calls it. Without a word of ours the name stands.
pub(crate) fn plain(lang: Lang, name: &str) -> &str {
    lang.pick(turkish(name), None).unwrap_or(name)
}

/// What the DM reads: the word, and the name the tools want.
pub(crate) fn coded(lang: Lang, name: &str) -> String {
    match lang.pick(turkish(name), None) {
        Some(word) => format!("{word} [{name}]"),
        None => name.to_owned(),
    }
}

/// Whether the model means this item or tile, whichever way it writes it.
pub(crate) fn means(text: &str, name: &str) -> bool {
    let text = text.split('[').next().filter(|t| !t.trim().is_empty()).unwrap_or(text).trim();
    same_name(&text.replace(' ', "_"), name) || turkish(name).is_some_and(|word| same_name(word, text))
}

pub(crate) fn skill(lang: Lang, skill: Skill) -> String {
    use Skill::*;
    let word = match skill {
        Acrobatics => "Akrobasi",
        AnimalHandling => "Hayvan Terbiyesi",
        Arcana => "Büyü Bilgisi",
        Athletics => "Atletizm",
        Deception => "Aldatma",
        History => "Tarih",
        Insight => "Sezgi",
        Intimidation => "Gözdağı",
        Investigation => "Araştırma",
        Medicine => "Tıp",
        Nature => "Doğa",
        Perception => "Algı",
        Performance => "Gösteri",
        Persuasion => "İkna",
        Religion => "Din",
        SleightOfHand => "El Çabukluğu",
        Stealth => "Gizlilik",
        Survival => "Hayatta Kalma",
    };
    say!(lang, "{word}", "{skill:?}")
}

pub(crate) fn monster(lang: Lang, kind: Monster) -> &'static str {
    use Monster::*;
    let word = match kind {
        Bandit => "haydut",
        Cultist => "tarikatçı",
        Guard => "muhafız",
        Noble => "soylu",
        Scout => "izci",
        Tough => "kabadayı",
        Spy => "casus",
        BanditCaptain => "haydut reisi",
        GoblinMinion => "goblin çırağı",
        Goblin => "goblin",
        GoblinBoss => "goblin reisi",
        Kobold => "kobold",
        GiantRat => "dev sıçan",
        Mastiff => "bekçi köpeği",
        Wolf => "kurt",
        DireWolf => "ulu kurt",
        Boar => "yaban domuzu",
        BlackBear => "kara ayı",
        BrownBear => "boz ayı",
        GiantSpider => "dev örümcek",
        Skeleton => "iskelet",
        Zombie => "zombi",
        Shadow => "gölge",
        Ghoul => "gulyabani",
        AnimatedArmor => "canlı zırh",
        Ogre => "ogre",
    };
    lang.pick(word, kind.name())
}

pub(crate) fn species(lang: Lang, species: Species) -> String {
    let word = match species {
        Species::Human => "İnsan",
        Species::Elf => "Elf",
        Species::Dwarf => "Cüce",
        Species::Halfling => "Buçukluk",
        Species::Dragonborn => "Ejderdoğan",
        Species::Gnome => "Gnom",
        Species::Goliath => "Golyat",
        Species::Orc => "Ork",
        Species::Tiefling => "Tiefling",
    };
    say!(lang, "{word}", "{species:?}")
}

pub(crate) fn class(lang: Lang, class: Class) -> String {
    let word = match class {
        Class::Fighter => "Savaşçı",
        Class::Rogue => "Hırsız",
        Class::Wizard => "Büyücü",
        Class::Cleric => "Rahip",
        Class::Barbarian => "Barbar",
        Class::Bard => "Ozan",
        Class::Druid => "Druid",
        Class::Monk => "Keşiş",
        Class::Paladin => "Paladin",
        Class::Ranger => "Korucu",
        Class::Sorcerer => "Sihirbaz",
        Class::Warlock => "Efsuncu",
        Class::Alchemist => "Simyacı",
        Class::Runeblade => "Rün Kılıcı",
        Class::Witch => "Cadı",
        Class::Shieldbearer => "Kalkancı",
    };
    say!(lang, "{word}", "{class:?}")
}

/// What everybody of a class becomes at level 3.
pub(crate) fn path(lang: Lang, class: Class) -> &'static str {
    let (tr, en) = match class {
        Class::Fighter => ("Şampiyon", "Champion"),
        Class::Rogue => ("Usta Hırsız", "Thief"),
        Class::Wizard => ("Yıkım Büyücüsü", "Evoker"),
        Class::Cleric => ("Yaşam Rahibi", "Life Domain"),
        Class::Barbarian => ("Gözü Dönmüş", "Berserker"),
        Class::Bard => ("İrfan Ozanı", "College of Lore"),
        Class::Druid => ("Toprak Çemberi", "Circle of the Land"),
        Class::Monk => ("Açık El", "Open Hand"),
        Class::Paladin => ("Adanmışlık Yemini", "Oath of Devotion"),
        Class::Ranger => ("Avcı", "Hunter"),
        Class::Sorcerer => ("Ejder Kanı", "Draconic Sorcery"),
        Class::Warlock => ("İblisle Anlaşma", "Fiend Patron"),
        Class::Alchemist => ("Patlayıcı Ustası", "Blastmaker"),
        Class::Runeblade => ("Yankılanan Rün", "Echoing Rune"),
        Class::Witch => ("Çifte Nazar", "Double Eye"),
        Class::Shieldbearer => ("Yaşayan Sur", "Living Rampart"),
    };
    lang.pick(tr, en)
}

pub(crate) fn fact(lang: Lang, kind: FactKind) -> String {
    let word = match kind {
        FactKind::Promise => "Söz",
        FactKind::Clue => "İpucu",
        FactKind::Death => "Ölüm",
        FactKind::Deal => "Anlaşma",
        FactKind::Enemy => "Düşman",
        FactKind::Quest => "Görev",
        FactKind::Other => "Not",
    };
    say!(lang, "{word}", "{kind:?}")
}

pub(crate) fn traits(lang: Lang, species: Species) -> &'static str {
    let word = match species {
        Species::Human => "",
        Species::Elf => "karanlıkta görür, büyüyle uyutulamaz",
        Species::Dwarf => "karanlıkta görür, zehre dayanıklıdır",
        Species::Halfling => "ufak tefek ve çeviktir, cesurdur, şanslıdır",
        Species::Dragonborn => "pulludur ve ejder başlıdır, ateş püskürtür, ateşten az zarar görür",
        Species::Gnome => {
            "ufak tefektir, karanlıkta görür, büyüyle zor kandırılır, küçük yanılsamalar yapar, küçük hayvanlarla konuşur"
        }
        Species::Goliath => "her insandan uzundur, iki kat yük taşır, tutup durdurmak zordur",
        Species::Orc => "dişleri uzundur, karanlıkta görür, kolay kolay yıkılmaz",
        Species::Tiefling => {
            "boynuzlu ve kuyrukludur, karanlıkta görür, ateşten az zarar görür, küçük mucizeler yapar"
        }
    };
    lang.pick(word, species.traits())
}

pub(crate) fn cantrips(lang: Lang, class: Class) -> &'static [&'static str] {
    let words: &[&str] = match class {
        Class::Bard => &["Dans Eden Işıklar"],
        Class::Druid => &["Druid İşi"],
        Class::Warlock | Class::Witch => &["El Çabukluğu Büyüsü"],
        Class::Alchemist => &["Onarma"],
        Class::Runeblade => &["Işık"],
        Class::Wizard | Class::Sorcerer => &["Işık", "Büyücü Eli", "El Çabukluğu Büyüsü"],
        Class::Cleric => &["Işık", "Yol Gösterme", "Mucize"],
        _ => &[],
    };
    lang.pick(words, class.cantrips())
}

pub(crate) fn rule_error(lang: Lang, e: RuleError) -> String {
    let word = match e {
        RuleError::DcOutOfRange => "zorluk 5 ile 30 arasında olmalı",
        RuleError::NotAwake => "karakter kendinde değil",
        RuleError::NotDying => "karakter ölüm kalım zarı atmıyor",
        RuleError::Dead => "karakter ölü",
        RuleError::AmountOutOfRange => "miktar sıfırdan büyük olmalı",
        RuleError::NotInBag => "çantada öyle bir şey yok",
        RuleError::NothingLeft => "bir sonraki dinlenmeye kadar hakkı kalmadı",
        RuleError::NotWearable => "bu giyilemez ve elde tutulamaz",
    };
    say!(lang, "{word}", "{e}")
}

#[cfg(test)]
mod tests {
    use zar_rules::ItemKind;

    use super::*;
    use crate::{Ground, Object};

    /// Player and model should read the same words.
    #[test]
    fn the_interface_uses_the_same_words() {
        let ui = include_str!("../../../src/lib/i18n.ts");
        let ui = ui.replace("\r\n", "\n");
        let check =
            |key: String, word: &str| assert!(ui.contains(&format!("'{key}': '{word}',")), "{key} {word}");
        let items = ItemKind::ALL.iter().map(|k| k.name());
        let tiles = Ground::ALL.iter().map(|g| g.name()).chain(Object::ALL.iter().map(|o| o.name()));
        for name in items.chain(tiles) {
            check(format!("tile.{name}"), turkish(name).expect(name));
        }
        Species::ALL.iter().for_each(|&s| check(format!("species.{s:?}"), &species(Lang::Tr, s)));
        for c in Class::ALL {
            check(format!("class.{c:?}"), &class(Lang::Tr, c));
            check(format!("path.{c:?}"), path(Lang::Tr, c));
            check(format!("magic.{c:?}"), &cantrips(Lang::Tr, c).join(", "));
        }
        for &m in Monster::ALL {
            check(format!("monster.{}", m.name()), monster(Lang::Tr, m));
        }
        for s in [
            "acrobatics",
            "animal_handling",
            "arcana",
            "athletics",
            "deception",
            "history",
            "insight",
            "intimidation",
            "investigation",
            "medicine",
            "nature",
            "perception",
            "performance",
            "persuasion",
            "religion",
            "sleight_of_hand",
            "stealth",
            "survival",
        ] {
            check(format!("skill.{s}"), &skill(Lang::Tr, serde_json::from_value(s.into()).unwrap()));
        }
        for k in ["promise", "clue", "death", "deal", "enemy", "quest", "other"] {
            check(format!("fact.{k}"), &fact(Lang::Tr, serde_json::from_value(k.into()).unwrap()));
        }
    }

    #[test]
    fn things_are_understood_however_they_are_written() {
        for text in ["chain_mail", "chain mail", "Zincir zırh", "zincir zırh [chain_mail]"] {
            assert!(means(text, "chain_mail"), "{text}");
        }
        assert!(!means("Zincir", "chain_mail") && !means("Topuz", "flail"));
    }
}
