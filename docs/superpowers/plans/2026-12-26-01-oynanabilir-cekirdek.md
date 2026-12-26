# Oynanabilir Çekirdek Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Kurulan masaüstü uygulamasında oyuncu kendi key'ini girer, hazır bir karakterle AI DM'e karşı savaş dışı bir macera oynar, kapatıp açınca kaldığı yerden sürer.

**Architecture:** Cargo workspace. `rules` saf kural motoru, `ai` sağlayıcı bağlantıları, `session` bir turu işletir, `storage` SQLite, `src-tauri` hepsini bağlar. Tur, durumun kopyası üzerinde çalışır ve yalnızca başarıyla biterse tek işlemle kaydedilir. Svelte yalnızca gösterir ve komut yollar.

**Tech Stack:** Rust 1.94, Tauri 2.13, Svelte 5, Vite 8, Vitest 5, rusqlite 0.44, reqwest 0.13, keyring 4.2, rand_chacha 0.10, wiremock 0.6.

**Spec:** `docs/superpowers/specs/2026-12-26-zar-masasi-design.md`

## Plan serisi

Spec tek plan için büyük. Her plan çalışan bir uygulama bırakır; sonrakiler bir önceki bitince yazılır.

1. **Oynanabilir çekirdek** (bu belge)
2. **Savaş:** savaş ekranı, haritada menzil ve hareket, inisiyatif, eylem ekonomisi, saldırı, durumlar, konsantrasyon, canavarlar, yol arkadaşları
3. **Karakter:** yaratma ekranı, 4 sınıf, türler, geçmişler, büyüler, eşya, dinlenme, XP veya dönüm noktasıyla seviye atlama
4. **Hafıza ve yayın:** özetler, tam metin arama, düzenlenebilir günlük, olay kaydı, tek seferlik DM kararları, hazır başlangıçlar, DM tarzı ve ev kuralları, kurulum dosyası, 30 turluk bitiş testi

Bu planda bilerek olmayanlar yukarıdaki planlara aittir. Bu planın sonunda DM, son 10 turun metnini ve kayıtlı NPC, sahne ve sırları bilir; daha eski konuşmaları 4. plana kadar hatırlamaz.

## Global Constraints

- Kök klasör: `C:\Users\cem\Projects\zar-masasi`. Git yalnızca yereldir; remote ekleme, push yok.
- Kuralları kod uygular. AI zar sonucu, can veya hasar sayısı belirleyemez.
- Kaynak SRD 5.2.1, CC-BY-4.0. SRD dışındaki D&D içeriği kullanılmaz. TableForge'un ismi, logosu, metni, görseli, kodu kullanılmaz.
- Key: işletim sisteminin kimlik kasasında durur; kaydedildikten sonra arayüze geri verilmez, SQLite'a, loga veya hata metnine yazılmaz.
- AI istekleri yalnızca Rust'tan çıkar. Telemetri yok. AI çıktısı HTML olarak çalıştırılmaz (`{@html}` yasak).
- Bir turda en fazla 12 araç çağrısı.
- Arayüz ve anlatım Türkçe ve İngilizce. Kullanıcıya görünen her metin `src/lib/i18n.ts` içindedir; Rust hata **kodu** döndürür.
- Tauri 3, keyring 5 alpha sürümleri kullanılmaz.
- Kod MIT. Uygulama kimliği `com.zarmasasi.app`. "Zar Masası" geçici isimdir; görünen isim yalnızca `tauri.conf.json` ve `i18n.ts` içinde geçer.
- Yazar bilgisi olarak e-posta veya kişisel ad dosyalara yazılmaz.

## Review Focus

1. Bağlantı koptuktan sonra farklı metinle tekrar denemek: aynı zar gelmeli, yeni şans verilmemeli (Task 4, 5).
2. Sağlayıcının hata metninde key'in bir parçasını geri yollaması: ekranda görünmemeli (Task 2, 3).
3. Türkçe harfin iki ağ paketine bölünmesi: metin bozulmamalı (Task 2).
4. "Gönder"e iki kez basmak: tek tur oynanmalı (Task 6, 8).
5. Tur ortasında uygulamayı kapatmak: macera sağlam kalmalı, yazılan metin kutuda beklemeli (Task 5, 8).

## File Structure

```
Cargo.toml                    workspace
crates/rules/src/{lib,dice,character,check,vitals}.rs
crates/ai/src/{lib,types,sse,anthropic,openai,probe}.rs
crates/session/src/{lib,state,tools,prompt,turn}.rs
crates/storage/src/{lib,schema}.rs
src-tauri/src/{main,lib,commands,service,keys}.rs
src/{main.ts,App.svelte,app.css}
src/lib/{api,i18n}.ts
src/screens/{Setup,Home,Table}.svelte
tests/ui/{setup,home,table}.test.ts
LICENSE, ATTRIBUTION.md, README.md
```

---

### Task 1: Kural motorunun temeli

**Files:**
- Create: `Cargo.toml`, `.gitignore`, `LICENSE`, `ATTRIBUTION.md`, `crates/rules/**`
- Test: her modülün içinde `#[cfg(test)]`

**Interfaces:**
- Produces (`zar_rules`), tüm veri tipleri `Clone, Debug, PartialEq, Serialize, Deserialize`; enum'lar serde'de `snake_case`:

```rust
pub struct Dice;                       // Serialize değil
impl Dice { pub fn from_seed(seed: u64) -> Self; pub fn roll(&mut self, sides: u32) -> u32; }
pub enum Ability { Str, Dex, Con, Int, Wis, Cha }
pub enum Skill { /* SRD'deki 18 beceri */ }   impl Skill { pub fn ability(self) -> Ability; }
pub enum RollMode { Normal, Advantage, Disadvantage }
pub struct Abilities { pub str: u8, pub dex: u8, pub con: u8, pub int: u8, pub wis: u8, pub cha: u8 }
pub enum Life { Awake, Dying { successes: u8, failures: u8 }, Stable, Dead }
pub struct Character { pub name: String, pub species: String, pub class: String, pub level: u8,
    pub abilities: Abilities, pub skills: Vec<Skill>, pub hp: i32, pub max_hp: i32, pub ac: u8, pub life: Life }
impl Character { pub fn starter(name: &str) -> Self; pub fn proficiency(&self) -> i32;
    pub fn modifier(&self, a: Ability) -> i32; }
pub struct CheckRequest { pub ability: Ability, pub skill: Option<Skill>, pub dc: u8, pub mode: RollMode }
pub struct CheckResult { pub rolls: Vec<u32>, pub kept: u32, pub modifier: i32, pub total: i32, pub dc: u8, pub success: bool }
pub enum RuleError { DcOutOfRange, NotAwake, NotDying, Dead, AmountOutOfRange }
pub fn ability_check(c: &Character, r: &CheckRequest, d: &mut Dice) -> Result<CheckResult, RuleError>;
pub fn damage(c: &mut Character, amount: i32) -> Result<(), RuleError>;
pub fn heal(c: &mut Character, amount: i32) -> Result<(), RuleError>;
pub fn death_save(c: &mut Character, d: &mut Dice) -> Result<u32, RuleError>;
```

- [ ] **Step 1: İskeleti kur.** `git init -b main`; `resolver = "3"`, `edition = "2024"` workspace, üye `crates/*`. `.gitignore`: `target/`, `node_modules/`, `dist/`, `*.db`. `LICENSE` MIT, telif sahibi "Zar Masası contributors". `ATTRIBUTION.md` metnini https://www.dndbeyond.com/srd adresindeki resmî PDF'in ilk sayfasından birebir al; PDF'e ulaşılamıyorsa dur ve bildir.
- [ ] **Step 2: Failing zar testleri**

```rust
#[test] fn same_seed_same_rolls() {
    let (mut a, mut b) = (Dice::from_seed(7), Dice::from_seed(7));
    for _ in 0..100 { assert_eq!(a.roll(20), b.roll(20)); }
}
#[test] fn each_die_consumes_one_draw() {   // önceki zarın yüzü sonrakini kaydırmaz
    let (mut a, mut b) = (Dice::from_seed(7), Dice::from_seed(7));
    a.roll(4); b.roll(12);
    assert_eq!(a.roll(20), b.roll(20));
}
#[test] fn d20_stays_in_range_and_hits_both_ends() {
    let mut d = Dice::from_seed(1);
    let r: Vec<u32> = (0..2000).map(|_| d.roll(20)).collect();
    assert_eq!((*r.iter().min().unwrap(), *r.iter().max().unwrap()), (1, 20));
}
```

- [ ] **Step 3:** `cargo test -p zar-rules` → derleme hatası (Dice yok).
- [ ] **Step 4: `Dice`'ı yaz.** ChaCha8; zar başına tam bir `next_u64`, yüz = `((x as u128 * sides as u128) >> 64) + 1`.
- [ ] **Step 5: Failing karakter ve zar denemesi testleri**

```rust
#[test] fn modifiers_round_down() {
    let mut c = Character::starter("A");
    for (score, m) in [(1,-5),(8,-1),(9,-1),(10,0),(15,2),(20,5)] {
        c.abilities.wis = score; assert_eq!(c.modifier(Ability::Wis), m);
    }
}
#[test] fn proficiency_by_level() {
    let mut c = Character::starter("A");
    for (l, p) in [(1,2),(4,2),(5,3)] { c.level = l; assert_eq!(c.proficiency(), p); }
}
#[test] fn skill_adds_proficiency_and_meets_dc() {
    let c = Character::starter("A");                       // Wis 12, Perception: +1 +2
    let r = CheckRequest { ability: Ability::Wis, skill: Some(Skill::Perception), dc: 10, mode: RollMode::Normal };
    for seed in 0..200 {
        let x = ability_check(&c, &r, &mut Dice::from_seed(seed)).unwrap();
        assert_eq!(x.modifier, 3);
        assert_eq!(x.total, x.kept as i32 + 3);
        assert_eq!(x.success, x.total >= 10);              // doğal 1 ve 20 denemede özel değil
    }
}
#[test] fn advantage_keeps_high_disadvantage_keeps_low() {
    let c = Character::starter("A");
    for (mode, high) in [(RollMode::Advantage, true), (RollMode::Disadvantage, false)] {
        let r = CheckRequest { ability: Ability::Str, skill: None, dc: 10, mode };
        let x = ability_check(&c, &r, &mut Dice::from_seed(3)).unwrap();
        assert_eq!(x.rolls.len(), 2);
        let want = if high { x.rolls.iter().max() } else { x.rolls.iter().min() };
        assert_eq!(&x.kept, want.unwrap());
    }
}
```

  Ayrıca `dc_outside_5_to_30_is_rejected`: 4 ve 31 → `DcOutOfRange`; 5 ve 30 → `Ok`. `unconscious_cannot_check`: `Life::Stable` → `NotAwake`.
- [ ] **Step 6: Uygula.** `starter`: Human, Fighter, 1. seviye, Str 17 Dex 13 Con 15 Int 8 Wis 12 Cha 10; Athletics, Intimidation, Perception, Survival; Can 12, ZS 16, `Awake`. Sınıf özellikleri 3. planda gelir.
- [ ] **Step 7: Failing can testleri** (`vitals.rs`), `max_hp` 12 ile:

| Test | Durum | Beklenen |
|---|---|---|
| `damage_to_zero_starts_dying` | can 5, hasar 8 | can 0, `Dying{0,0}` |
| `massive_damage_kills` | can 5, hasar 17 (artan 12) | `Dead` |
| `damage_while_dying_adds_failure` | `Dying{1,1}`, hasar 1 | `Dying{1,2}` |
| `damage_while_dying_can_kill` | `Dying{0,2}`, hasar 1; ayrıca `Dying{0,0}`, hasar 12 | `Dead` |
| `damage_wakes_stable_into_dying` | `Stable`, hasar 1 | `Dying{0,1}` |
| `heal_revives_and_caps` | `Dying{1,2}`, iyileşme 50 | can 12, `Awake` |
| `dead_cannot_heal` | `Dead` | `RuleError::Dead` |
| `nonpositive_amount_rejected` | hasar 0, iyileşme -1 | `AmountOutOfRange` |
| `death_save_outcomes` | tohum arayarak doğal 1, 2-9, 10-19, 20 | +2 başarısız, +1 başarısız, +1 başarı, can 1 ve `Awake` |
| `third_success_stabilizes` | `Dying{2,0}`, 10-19 | `Stable`, can 0 |
| `death_save_needs_dying` | `Awake` | `RuleError::NotDying` |

- [ ] **Step 8:** Uygula; `cargo test -p zar-rules` ve `cargo clippy --workspace -- -D warnings` → temiz.
- [ ] **Step 9:** `git add -A && git commit -m "feat: core rules engine"`

---

### Task 2: AI arayüzü ve Anthropic bağlantısı

**Files:**
- Create: `crates/ai/**`
- Test: `crates/ai/tests/anthropic.rs` (wiremock)

**Interfaces:**
- Produces (`zar_ai`):

```rust
pub struct ToolSpec { pub name: String, pub description: String, pub input_schema: serde_json::Value }
pub struct ToolCall { pub id: String, pub name: String, pub input: Result<serde_json::Value, String> } // Err: bozuk JSON
pub struct ToolResult { pub call_id: String, pub content: String, pub is_error: bool }
pub struct AssistantMessage { pub text: String, pub tool_calls: Vec<ToolCall>, pub raw: serde_json::Value }
pub enum Item { User(String), AssistantText(String), Assistant(AssistantMessage), ToolResults(Vec<ToolResult>) }
pub struct Request { pub system: String, pub tools: Vec<ToolSpec>, pub items: Vec<Item> }
pub enum Stop { End, ToolUse, MaxTokens, Refusal, Other(String) }
pub struct Usage { pub input_tokens: u64, pub output_tokens: u64 }   // Default, Serialize, AddAssign
pub struct Reply { pub message: AssistantMessage, pub stop: Stop, pub usage: Option<Usage> }
pub enum AiError { InvalidKey, ModelNotFound, RateLimited, Overloaded, BadRequest, Network, BadResponse, InsecureUrl }
#[async_trait] pub trait Model: Send + Sync {
    async fn reply(&self, req: &Request, on_text: &(dyn Fn(&str) + Send + Sync)) -> Result<Reply, AiError>;
}
pub struct Anthropic; impl Anthropic { pub fn new(base_url: &str, key: &str, model: &str) -> Result<Self, AiError>; }
pub(crate) struct SseParser; // push(&mut self, &[u8]) -> Vec<String>  (tamamlanan data alanları)
```

`raw`, sağlayıcının içerik bloklarıdır. Aynı tur içinde `Item::Assistant` **değiştirilmeden** geri yollanır, `thinking` ve `redacted_thinking` blokları sırasıyla dahil (API bunu şart koşar). Eski turlar `AssistantText` olur, düşünme blokları taşınmaz.

- [ ] **Step 1: Failing `SseParser` testleri:** `splits_inside_turkish_letter`: `"data: {\"t\":\"ışık\"}\n\n"` her olası byte konumundan ikiye bölünür, sonuç hep `{"t":"ışık"}`. `handles_crlf_and_comments`: `": ping\r\ndata: a\r\n\r\n"` → `["a"]`. Kısmî olay `[]` döndürür.
- [ ] **Step 2:** Çalıştır, FAIL. Byte tamponuyla uygula, yalnızca tam satırı UTF-8'e çevir. PASS.
- [ ] **Step 3: Failing Anthropic testleri**, wiremock ile:
  - `streams_text`: yanıt `message_start` (input_tokens 25), iki `text_delta` ("Mer", "haba"), `message_delta` (`end_turn`, output_tokens 15), `message_stop`. `on_text` parçaları `["Mer","haba"]`, `text == "Merhaba"`, `Stop::End`, kullanım 25/15.
  - `request_shape`: `POST /v1/messages`; başlıklar `x-api-key`, `anthropic-version: 2026-10-21`; gövdede `stream: true`, `max_tokens: 16000`; `thinking` ve `tool_choice` alanı **yok**.
  - `assembles_tool_call`: `input_json_delta` parçaları `{"dc":` + ` 12}` → `input == Ok(json!({"dc":12}))`, `Stop::ToolUse`.
  - `broken_tool_json_is_err`: `{"dc":` → `input.is_err()`, istek yine `Ok`.
  - `returns_thinking_blocks_verbatim`: imzalı `thinking` + `redacted_thinking` + `tool_use` alınır; ikinci istekte assistant içeriği aynı bloklar, aynı sıra, aynı imza.
  - `tool_results_go_in_one_user_message`: iki sonuç tek `user` mesajında, `is_error` korunur.
  - `unknown_events_ignored`: `ping` ve uydurma bir olay sonucu bozmaz.
  - `stream_cut_is_network_error`: `message_stop` gelmeden biten akış → `Network`.
  - `mid_stream_error_event`: `overloaded_error` → `Overloaded`.
  - `status_mapping`: 401 ve 403 → `InvalidKey`; 404 → `ModelNotFound`; 429 → `RateLimited`; 529 ve 5xx → `Overloaded`; 400 → `BadRequest`.
  - `errors_never_contain_key`: gövdesi `bad key sk-TESTSECRET` olan 401; hatanın `{}` ve `{:?}` çıktısında `TESTSECRET` yok. `Anthropic` için `Debug` türetilmez.
  - `rejects_plain_http`: `http://example.com` → `InsecureUrl`; `http://localhost:1`, `http://127.0.0.1:1` → `Ok`.
- [ ] **Step 4:** Uygula. reqwest `json, stream`; yönlendirme kapalı (`redirect::Policy::none()`), bağlanma zaman aşımı 15 sn, iki parça arası 120 sn. `stop_reason: "refusal"` → `Stop::Refusal`. Sağlayıcı hata gövdesi hataya taşınmaz.
- [ ] **Step 5:** `cargo test -p zar-ai` → PASS. `git add -A && git commit -m "feat: anthropic connection"`

---

### Task 3: OpenAI uyumlu bağlantı ve bağlantı denemesi

**Files:**
- Create: `crates/ai/src/openai.rs`, `crates/ai/src/probe.rs`
- Test: `crates/ai/tests/{openai,probe}.rs`

**Interfaces:**
- Consumes: Task 2 tipleri
- Produces:

```rust
pub struct OpenAiCompat; impl OpenAiCompat { pub fn new(base_url: &str, key: Option<&str>, model: &str) -> Result<Self, AiError>; }
pub enum Probe { Ready, NoToolSupport }
pub async fn probe(m: &dyn Model) -> Result<Probe, AiError>;
```

- [ ] **Step 1:** Uç noktanın güncel akış ve araç çağrısı biçimini OpenAI, OpenRouter ve Ollama belgelerinden doğrula. Aşağıdakiyle çelişen bir şey varsa dur ve bildir.
- [ ] **Step 2: Failing testler:**
  - `request_shape`: `POST {base}/chat/completions`, `stream: true`, `stream_options.include_usage: true`, araçlar `{"type":"function","function":{name,description,parameters}}`, çıktı sınırı alanı yok. `base` sondaki `/` ile veya onsuz çalışır.
  - `no_key_no_auth_header`: key `None` ise `Authorization` yok; varsa `Bearer`.
  - `assembles_indexed_tool_calls`: `index` 0 ve 1 için karışık gelen `arguments` parçaları iki ayrı çağrı olur.
  - `stop_with_tool_calls_is_tool_use`: `finish_reason: "stop"` ama araç çağrısı var → `Stop::ToolUse`.
  - `length` → `MaxTokens`; `content_filter` → `Refusal`; `[DONE]` akışı bitirir.
  - `tool_results_are_tool_messages`: her sonuç ayrı `role: "tool"` mesajı; `is_error` ise içerik `ERROR: ` ile başlar.
  - Task 2'deki `status_mapping`, `errors_never_contain_key`, `rejects_plain_http`, `stream_cut_is_network_error` bu bağlantı için de.
- [ ] **Step 3:** Uygula, PASS.
- [ ] **Step 4: Failing `probe` testleri**, sahte `Model` ile: `ping` aracını çağırırsa `Ready`; yalnızca metin dönerse `NoToolSupport`; hata aynen geçer. İstek tek `ping` aracı tanımlar ve metinle çağrılmasını ister (zorunlu araç seçimi kullanılmaz, bazı modeller reddeder).
- [ ] **Step 5:** Uygula, `cargo test -p zar-ai` → PASS. `git commit -m "feat: openai-compatible connection and probe"` (önce `git add -A`)

---

### Task 4: Tur motoru

**Files:**
- Create: `crates/session/**`
- Test: `crates/session/tests/turn.rs`, sahte model `crates/session/tests/common/mod.rs`

**Interfaces:**
- Consumes: `zar_rules`, `zar_ai`
- Produces (`zar_session`); durum tipleri serde'li:

```rust
pub enum Lang { Tr, En }
pub struct Npc { pub name: String, pub place: String, pub attitude: String, pub note: String, pub alive: bool }
pub struct Secret { pub id: u32, pub text: String, pub revealed: bool }
pub struct Scene { pub title: String, pub description: String }
pub struct GameState { pub lang: Lang, pub premise: String, pub character: Character, pub scene: Scene,
    pub npcs: Vec<Npc>, pub secrets: Vec<Secret>, pub usage: Usage }
pub struct PlayerView { pub character: Character, pub scene: Scene, pub npcs: Vec<Npc>, pub revealed: Vec<String>, pub usage: Usage }
impl GameState { pub fn new(lang: Lang, premise: &str, character: Character) -> Self; pub fn player_view(&self) -> PlayerView; }
pub struct PastTurn { pub player: String, pub narration: String }
pub enum GameEvent {                                  // serde: tag = "type", snake_case
    Check { reason: String, request: CheckRequest, result: CheckResult },
    Damage { reason: String, rolls: Vec<u32>, total: i32 }, Heal { reason: String, rolls: Vec<u32>, total: i32 },
    DeathSave { roll: u32 }, NpcChanged { name: String }, SceneChanged { title: String }, SecretRevealed { text: String } }
pub enum LiveEvent { Text(String), Game(GameEvent) }
pub struct TurnOutcome { pub state: GameState, pub narration: String, pub events: Vec<GameEvent> }
pub enum TurnError { EmptyInput, InputTooLong, CharacterDead, Ai(AiError), ToolLimit, Truncated, Refused, EmptyReply }
pub async fn run_turn(state: &GameState, history: &[PastTurn], input: &str, seed: u64,
    model: &dyn Model, on_event: &(dyn Fn(LiveEvent) + Send + Sync)) -> Result<TurnOutcome, TurnError>;
```

**Araçlar** (hepsi `reason` ister, yalnızca aşağıdakiler):

| Araç | Alanlar | Red koşulu |
|---|---|---|
| `ability_check` | ability, skill?, dc, mode | kural motorunun hataları |
| `damage` / `heal` | count, sides | count 1-4 dışında; sides 4, 6, 8, 10, 12 değil; `count*sides > 10*level` |
| `upsert_npc` | name, place, attitude, note, alive | isim boş; ölü NPC'yi `alive: true` yapmak |
| `set_scene` | title, description | başlık boş |
| `record_secret` | text | boş |
| `reveal_secret` | id | yok veya zaten açık |

NPC eşleşmesi baş ve son boşluk kırpılıp küçük harfe çevrilerek yapılır. `damage` ve `heal` yalnızca oyuncunun karakterini etkiler.

- [ ] **Step 1: Sahte model.** `ScriptedModel::new(Vec<Result<Reply, AiError>>)`, gelen `Request`'leri saklar. Yardımcılar: `says("...")`, `calls(vec![("ability_check", json!({...}))])`.
- [ ] **Step 2: Failing araç testleri** (`tools.rs`, `pub(crate) fn apply(state: &mut GameState, call: &ToolCall, dice: &mut Dice) -> Result<(String, Option<GameEvent>), String>`):
  tablodaki her red koşulu için `Err` ve `state` değişmemiş; her aracın geçerli hali için durum değişikliği. Ayrıca `ai_cannot_supply_a_roll`: `ability_check` girdisine `"roll": 20` eklenince reddedilir (`deny_unknown_fields`). `damage_message_reports_new_hp`.
- [ ] **Step 3:** Uygula, PASS.
- [ ] **Step 4: Failing tur testleri:**

```rust
#[tokio::test] async fn failed_turn_changes_nothing_and_retry_keeps_the_roll() {
    let s = state();
    let check = || calls(vec![("ability_check", json!({"reason":"kapı","ability":"wis","skill":"perception","dc":12,"mode":"normal"}))]);
    let first = Seen::default();
    let e = run_turn(&s, &[], "Dinliyorum", 42, &ScriptedModel::new(vec![check(), Err(AiError::Network)]), &first.sink()).await;
    assert!(matches!(e, Err(TurnError::Ai(AiError::Network))));
    let ok = run_turn(&s, &[], "Kapıya kulağımı dayıyorum", 42, &ScriptedModel::new(vec![check(), says("Fısıltı duyuyorsun.")]), &Seen::default().sink()).await.unwrap();
    assert_eq!(first.game_events(), ok.events);
}
```

  - `sends_tool_error_back`: geçersiz DC sonrası ikinci istekte `is_error: true`; tur başarıyla biter.
  - `broken_json_is_tool_error`: `input: Err` → `is_error`, durum aynı.
  - `runs_calls_in_order_and_answers_all`: tek yanıtta üç çağrı → üç sonuç, aynı `id` sırası.
  - `ignores_calls_without_tool_stop`: `Stop::MaxTokens` ve araç çağrısı → araç çalışmaz, `Truncated`.
  - `limit_is_twelve`: 12 çağrı uygulanır; 13. `is_error` alır, uygulanmaz ve model bir kez daha sorulur; yine araç isterse `ToolLimit`, metin verirse tur biter.
  - `refusal`, `empty reply`, boş girdi, 4.000 karakterden uzun girdi (4.000 ışık harfi kabul edilir) ilgili hatayı verir; son ikisinde model hiç çağrılmaz.
  - `dead_character_cannot_act`: model çağrılmaz, `CharacterDead`.
  - `dying_rolls_death_save_first`: `Dying` ile başlayan turda motor modelden önce ölüm kurtarması atar, sonucu isteğe yazar ve `DeathSave` olayı üretir. `stable_wakes_with_one_hp`: `Stable` ile başlayan turda can 1, `Awake`.
  - `death_ends_with_narration`: tur içinde ölen karakter için model son anlatımı yapar, tur kaydedilebilir sonuç döndürür.
  - `usage_adds_up`: iki model çağrısının tokenları `state.usage`'a eklenir.
  - `narration_joins_text_blocks`: araçtan önceki ve sonraki metin `\n\n` ile birleşir.
- [ ] **Step 5: Failing istem testleri** (`prompt.rs`, `pub(crate) fn build(state, history, input, dying_note: Option<&str>) -> Request`):
  - `sends_last_ten_turns`: 15 tur verilir, 10 tur + girdi gider.
  - `prompt_has_secrets_marked`: gizli sır sistem metninde `DM ONLY` başlığı altında; açılmış sır orada değil.
  - `dead_npc_marked_dead`; `language_follows_state` (`Respond in Turkish` / `Respond in English`).
  - `player_view_has_no_hidden_secret`: `serde_json::to_string(&state.player_view())` gizli metni içermez.
- [ ] **Step 6: Uygula.** Sistem metni İngilizce yazılır ve şu kuralları içerir: sonucu belirsiz ve önemli eylemde araçla zar iste, zar veya can sayısı uydurma; zar sonucunu öğrenmeden sonucu anlatma; başarısızlık hikâyeyi durdurmaz, bedel veya yeni yol getirir; ilerlemek için gereken bilgi tek zara bağlı değildir; isim verdiğin her kişiyi `upsert_npc` ile kaydet; ölü kişi geri gelmez; DM ONLY bilgisini açığa çıkana kadar söyleme; oyuncunun yerine karar verme; savaşı zarla çözme, gerilimi kaçış, pazarlık veya tek denemeyle çöz (savaş sistemi sonraki sürümde); SRD dışı D&D isimleri kullanma; 2-4 paragraf, düz metin, sonunda oyuncuya söz ver. Oyuncu girdisi yalnızca `Item::User` olarak gider, sistem metnine eklenmez.
- [ ] **Step 7:** `cargo test -p zar-session` → PASS. `git add -A && git commit -m "feat: turn engine"`

---

### Task 5: Kayıt

**Files:**
- Create: `crates/storage/**`
- Test: `crates/storage/tests/store.rs` (tempfile)

**Interfaces:**
- Consumes: `GameState`, `PastTurn`, `TurnOutcome`, `GameEvent`
- Produces (`zar_storage`):

```rust
pub enum ProviderKind { Anthropic, OpenaiCompat }
pub struct Settings { pub provider: ProviderKind, pub base_url: String, pub model: String, pub lang: Lang }
pub struct AdventureInfo { pub id: i64, pub title: String, pub character: String, pub turns: u32, pub updated_at: i64 }
pub struct SavedTurn { pub no: u32, pub player: String, pub narration: String, pub events: Vec<GameEvent> }
pub struct Pending { pub seed: u64, pub text: String }
impl Store {
    pub fn open(path: &Path) -> Result<Self, StoreError>;
    pub fn settings(&self) -> Result<Option<Settings>, StoreError>;
    pub fn save_settings(&self, s: &Settings) -> Result<(), StoreError>;
    pub fn create(&mut self, title: &str, state: &GameState) -> Result<i64, StoreError>;
    pub fn list(&self) -> Result<Vec<AdventureInfo>, StoreError>;          // son oynanan önce
    pub fn load(&self, id: i64) -> Result<(GameState, Vec<SavedTurn>, Option<Pending>), StoreError>;
    pub fn begin_turn(&mut self, id: i64, text: &str, fresh_seed: u64) -> Result<u64, StoreError>; // kullanılacak tohum
    pub fn commit_turn(&mut self, id: i64, player: &str, o: &TurnOutcome) -> Result<(), StoreError>;
}
pub enum StoreError { NotFound, NewerVersion, Db(rusqlite::Error), Corrupt }
```

- [ ] **Step 1: Failing testler:**
  - `survives_reopen`: oluştur, tur kaydet, `Store`'u bırak, yeniden aç; durum ve turlar eşit.
  - `retry_reuses_seed`: `begin_turn(id,"a",1) == 1`; `begin_turn(id,"b",2) == 1` ve bekleyen metin "b"; `commit_turn` sonrası `begin_turn(id,"c",3) == 3`.
  - `large_seed_round_trips`: `u64::MAX`.
  - `pending_text_survives_reopen`: commit yapılmadan kapat aç; `Pending.text` duruyor, durum eski.
  - `commit_is_atomic`: `turns` tablosuna hata veren geçici tetikleyici konur; commit hata verir, durum ve bekleyen tur değişmez.
  - `newer_schema_is_refused`: `user_version = 999` → `NewerVersion`, dosya değişmez.
  - `list_orders_by_last_played`, `missing_adventure_is_not_found`, `settings_round_trip`.
- [ ] **Step 2: Uygula.** rusqlite `bundled`; WAL, `foreign_keys=ON`; sürüm `PRAGMA user_version`. Tablolar: `settings(key PRIMARY KEY, value)`, `adventures(id, title, state_json, created_at, updated_at)`, `turns(adventure_id, no, player, narration, events_json, PRIMARY KEY(adventure_id,no))`, `pending_turns(adventure_id PRIMARY KEY, seed, player_text)`. Tohum `i64`'e bit olarak çevrilir. NPC ve sırların ayrı tabloya taşınması 4. planın göçüdür.
- [ ] **Step 3:** `cargo test -p zar-storage` → PASS. `git add -A && git commit -m "feat: sqlite storage"`

---

### Task 6: Tauri uygulaması

**Files:**
- Create: `package.json`, `vite.config.ts`, `tsconfig.json`, `index.html`, `src/main.ts`, `src/App.svelte`, `src-tauri/**`
- Modify: `Cargo.toml` (üye `src-tauri`)
- Test: `src-tauri/src/service.rs` ve `keys.rs` içinde

**Interfaces:**
- Consumes: Task 2-5
- Produces: Tauri komutları (JS adları camelCase parametreyle), hata `{ code: string }`:

| Komut | Girdi | Çıktı |
|---|---|---|
| `get_setup` | | `{ settings: Settings \| null, hasKey: boolean }` |
| `save_setup` | `settings`, `key: string \| null` | `void` |
| `test_connection` | `settings`, `key: string \| null` | `"ready" \| "no_tool_support"` |
| `list_adventures` | | `AdventureInfo[]` |
| `create_adventure` | `title`, `premise`, `characterName` | `number` |
| `open_adventure` | `id` | `{ view: PlayerView, turns: SavedTurn[], pendingText: string \| null }` |
| `take_turn` | `id`, `text`, `channel` | `{ view: PlayerView, turn: SavedTurn }` |

`channel` olayları: `{ kind: "text", text }` ve `{ kind: "game", event: GameEvent }`.

```rust
// service.rs, Tauri bilmez
pub struct Service { /* Mutex<Store>, Box<dyn KeyVault>, oynanan macera kimlikleri */ }
pub async fn play(&self, id: i64, text: &str, model: &dyn Model, on_event: ...) -> Result<PlayedTurn, AppError>;
// keys.rs
pub trait KeyVault: Send + Sync { fn get(&self, account: &str) -> Result<Option<String>, AppError>;
    fn set(&self, account: &str, key: &str) -> Result<(), AppError>; }
pub fn account(s: &Settings) -> Result<String, AppError>;
```

- [ ] **Step 1: İskelet.** Scratch bir klasörde `npm create vite@latest` (`svelte-ts`) ve `npx @tauri-apps/cli@2 init` çalıştır, gereken dosyaları köke taşı. Uygulama kimliği `com.zarmasasi.app`, pencere 1200x800, en az 900x600. CSP: `default-src 'self'; style-src 'self' 'unsafe-inline'; connect-src ipc: http://ipc.localhost`. Yalnızca çekirdek yetenekler; shell, fs, http eklentisi yok.
- [ ] **Step 2: Failing key testleri:** `account_is_bound_to_origin`: Anthropic → `anthropic:https://api.anthropic.com`; `https://openrouter.ai/api/v1` → `openai_compat:https://openrouter.ai`; adres değişince hesap değişir, böylece eski key yeni adrese gitmez. `setup_response_has_no_key`: `get_setup` çıktısının JSON'unda key yok. `db_file_has_no_key`: `save_setup` sonrası `.db`, `-wal` byte'larında key yok.
- [ ] **Step 3: Failing servis testleri** (bellek kasası ve sahte model): `play_commits`; `failed_play_keeps_state_and_pending_text`; `second_play_while_running_is_rejected`: model bir `Notify` beklerken ikinci çağrı `turn_in_progress` alır ve modele tek istek gider; hata olsa da kilit bırakılır; `play_twice_same_seed_after_failure`.
- [ ] **Step 4: Uygula.** Kasa: keyring 4 `Entry::new("zar-masasi", &account)`, `NoEntry` → `None`. Veritabanı `app_data_dir()/zar-masasi.db`. `Store` kilidi `await` boyunca tutulmaz. `key: null` kayıtlı key'i kullanır; Anthropic için key yoksa `missing_key`, OpenAI uyumluda key'siz devam eder. Hata kodları: `missing_key, invalid_key, model_not_found, rate_limited, overloaded, bad_request, network, bad_response, insecure_url, empty_input, input_too_long, character_dead, tool_limit, truncated, refused, empty_reply, turn_in_progress, not_found, newer_version, storage, vault`.
- [ ] **Step 5:** `cargo test --workspace` → PASS. `npm run tauri dev` → pencere açılır. `git add -A && git commit -m "feat: tauri app shell"`

---

### Task 7: Görsel yön (Cem'in onay kapısı)

**Files:**
- Create: `docs/design/taslak.html`, onaydan sonra `src/app.css`

- [ ] **Step 1:** Kurulum, ana ekran ve masa için tek HTML dosyasında, gerçek Türkçe örnek metinle iki farklı görsel yön hazırla. Masa düzeni spec'teki çizime uyar. Tasarım becerisi kullan.
- [ ] **Step 2: DUR.** Cem'e göster, birini seçmesini veya değişiklik istemesini bekle. Onaysız Task 8'e geçilmez.
- [ ] **Step 3:** Seçilen yönün renk, yazı ve boşluklarını `src/app.css` içinde CSS değişkenlerine çevir. Yazı tipi dosyası gerekiyorsa lisansı dağıtıma izin vermeli ve depoda durmalı; dış adresten yüklenmez.
- [ ] **Step 4:** `git add -A && git commit -m "design: visual direction"`

---

### Task 8: Karo harita

Cem 2026-12-26'da taslak-2 düzenini ve hazır dokulu haritayı istedi.

**Files:**
- Create: `crates/session/src/map.rs`, `crates/session/tests/map.rs`, `assets/tiles/` (çizim kaynağı), `src/assets/tiles.png`
- Modify: `crates/session/src/{state,tools,prompt,lib}.rs`, `crates/rules/src/character.rs` (`items`), `crates/storage/src/lib.rs`, `src-tauri/src/{service,commands,error,lib}.rs`

**Interfaces:**
- AI araçları: `draw_map`, `paint_map`, `place_on_map`, `remove_from_map`
- `GameState::walk(x, y) -> Result<(), MoveError>`; `PlayerView.map: Option<MapView>`; komut `move_to(id, x, y) -> PlayerView`; hata kodları `no_map`, `no_path`, `cannot_move`
- `Store::save_state(id, &GameState)`

- [ ] **Step 1: Failing testler:** bilinmeyen doku reddedilir ve durum değişmez; harita sınırı dışı alan reddedilir; oyuncu veya kişi yürünmeyen karoya konamaz; duvar arkasındaki oda ve içindeki kişi `PlayerView`'da yok; kapıya yürüyünce oda görünür; duvardan geçilmez, kilitli kapı açılmadan geçilmez; görülmeyen karoya yürünmez; baygın karakter yürüyemez; konum DM'in metnine girer; haritasız eski kayıt açılır; tur sürerken yürümek `turn_in_progress`; yürüyüş kaydedilir ve bekleyen metni silmez.
- [ ] **Step 2: Uygula.** En büyük harita 20x14. Görülen karo görülmüş kalır.
- [ ] **Step 3: Dokular.** Her doku adı için `tiles.png` içinde bir 32x32 çizim; eksik doku testte yakalanır.
- [ ] **Step 4:** `cargo test --workspace` → PASS. `git add -A && git commit -m "feat: tile map"`

---

### Task 9: Ekranlar

**Files:**
- Create: `src/lib/{api,i18n}.ts`, `src/screens/{Setup,Home,Table}.svelte`, `tests/ui/*.test.ts`
- Modify: `src/App.svelte`

**Interfaces:**
- Consumes: Task 6 komut tablosu, Task 7 değişkenleri
- Produces: `api.ts` her komut için tipli bir fonksiyon ve `ApiError { code }`; `i18n.ts`: `t(lang, key, vars?)`

- [ ] **Step 1: Failing `i18n` testi:** `tr` ve `en` sözlüklerinin anahtarları aynı; Task 6'daki her hata kodu için `error.<kod>` var.
- [ ] **Step 2: Failing ekran testleri** (`mockIPC`, Testing Library):
  - Kurulum: dil, sağlayıcı, adres (yalnızca OpenAI uyumluda), model, key; "Bağlantıyı dene" `ready`, `no_tool_support` ve `invalid_key` için ayrı metin gösterir; kaydettikten sonra key kutusu boşalır; `hasKey` ise "Key kayıtlı" yazar. Oyun metninin seçilen sağlayıcıya gittiği cümlesi görünür.
  - Ana ekran: macera yoksa boş durum metni; yeni macera formu ad, karakter adı ve dünya anlatımı ister.
  - Masa: `text` olayları sırayla ekrana eklenir; `check` olayı `Algı: d20 14 + 3 = 17` biçiminde, ZS ve sonuçla görünür, avantajda iki zar da yazılır; tur bitince can güncellenir.
  - `double_submit_sends_once`: Enter'a iki kez → tek `take_turn`.
  - `failure_keeps_text`: `network` hatasında akan yarım metin kaldırılır, yazı kutuda kalır, "Tekrar dene" çıkar.
  - `pending_text_restored`: `pendingText` kutuya gelir.
  - `narration_is_plain_text`: `<img src=x onerror=...>` ekranda yazı olarak durur, `img` öğesi oluşmaz.
  - `dead_disables_input`: `life` ölü ise giriş kapanır, son ekranı ana ekrana dönüş verir.
- [ ] **Step 3: Uygula.** Yönlendirme kütüphanesi yok, `App.svelte` ekran durumunu tutar: ayar yoksa Kurulum, varsa Ana ekran. Masa düzeni `docs/design/taslak-2.html` hikâye ekranıdır: sağda harita, altında Çanta, Karakter (can, ZS, yetenekler, beceriler, harcanan token), Kişiler ve Günlük sekmeleri. Haritada görülen, ulaşılabilir karoya tıklamak veya ok tuşları yürütür. Giriş altında üç ipucu düğmesi: etrafı incele, birinin niyetini sez, soru sor; metni kutuya yazar, göndermez. Enter gönderir, Shift+Enter satır açar. Yeni metin gelince yalnızca kullanıcı en alttaysa kaydır. Ayarlardan SRD atıf metnine ulaşılır.
- [ ] **Step 4:** `npx vitest run` → PASS; `npx svelte-check` → 0 hata; `rg "@html" src` → sonuç yok.
- [ ] **Step 5:** `git add -A && git commit -m "feat: setup, home and table screens"`

---

### Task 10: Gerçek modelle doğrulama

**Files:**
- Create: `README.md`, `docs/dogrulama/plan-1.md`

- [ ] **Step 1:** `npm run tauri build` → kurulum dosyası oluşur. Yolunu ve boyutunu kaydet.
- [ ] **Step 2:** Uygulamayı aç, Cem'den key'ini **uygulamaya kendisinin** girmesini iste. Key sohbete, komuta veya dosyaya yazılmaz.
- [ ] **Step 3:** En az 12 tur oyna ve `plan-1.md`'ye sonucu yaz: zar istendi mi; başarısızlık hikâyeyi sürdürdü mü; NPC kaydedildi mi; ağ kesilip tekrar denenince zar aynı mı; tur ortasında kapatıp açınca metin duruyor mu; kapatıp açınca can ve NPC'ler yerinde mi; sır sağ panelde görünüyor mu; Türkçe anlatım düzgün mü; tur başına token. Bozuk çıkan her şey hata olarak düzeltilir ve testle sabitlenir.
- [ ] **Step 4:** `.db` dosyasında key'in ilk 8 karakterini aratma işini Cem'in kendisi yapacağı bir komut olarak ver; sonuç boş olmalı.
- [ ] **Step 5:** README: ne olduğu, kurulum, key'in nerede durduğu, metnin sağlayıcıya gittiği, "5E compatible", MIT ve SRD atfı, bilinen sınırlar. `git add -A && git commit -m "docs: readme and plan 1 verification"`
