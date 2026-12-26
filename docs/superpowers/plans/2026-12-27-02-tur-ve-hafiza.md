# Two-step turn and memory Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The model decides, the program carries out, then the model narrates; story memory survives a fresh start every 30 turns; DeepSeek is the first provider.

**Architecture:** `session` runs a turn as decide (tools queue effects, `resolve` ends it), apply (dice and queued effects on the real copy), narrate (no tools). Memory lives in `GameState` as facts and chapters. `ai` gets a DeepSeek flavour of the OpenAI format.

**Tech Stack:** Rust workspace, Svelte 5, Tauri 2 (unchanged, no new dependencies).

**Spec:** `docs/superpowers/specs/2026-12-26-tur-ve-hafiza-design.md`, main spec `docs/superpowers/specs/2026-12-26-zar-masasi-design.md`

## Global Constraints

- A turn commits as one change; the same seed gives the same dice on a retry.
- At most 12 tool calls a turn.
- Nothing from the decide step reaches the player except game events after the program applied them.
- Hidden secrets go only to the decide step: never to the narrate step, the chapter summary, the journal or the interface.
- A chapter is 30 turns; a fresh model reads chapter summaries, records and the last 2 turns.
- DeepSeek: address `https://api.deepseek.com`, model `deepseek-flash`; other providers never receive its `thinking` field.
- Saves from plan 1 still open.
- All interface texts exist in Turkish and English.

## Review Focus

1. The model ends the decide step without `resolve`: it is asked once more, then the turn fails with its own text and nothing is saved.
2. The model reads and acts in the same reply: the action is refused, since it had not seen the answer yet.
3. An effect queued for success is invalid once the real dice are known (healing a character who just died): the turn goes on and the narrator is told it did not happen.
4. The player deletes a chapter or a record: old turns do not come back into the request and the deleted text is gone from it.
5. The summary call fails or returns nothing: the turn plays normally and the summary is tried again next turn.

### Task 1: DeepSeek provider

**Files:** Modify `crates/ai/src/{types,openai,probe}.rs`, `crates/storage/src/lib.rs`, `src-tauri/src/{keys,service}.rs`. Test `crates/ai/tests/openai.rs`, `src-tauri/tests/service.rs`.

**Interfaces — Produces:** `Request { system, tools, items, think: bool }`; `OpenAiCompat::deepseek(base_url: &str, key: &str, model: &str) -> Result<Self, AiError>`; `ProviderKind::Deepseek` (`"deepseek"`); `keys::DEEPSEEK_URL`.

- [ ] Tests: `deepseek_switches_thinking` (body has `thinking.type` `enabled` / `disabled` following `think`), `others_never_get_the_thinking_field`, service: a DeepSeek setup without a key gives `missing_key`, its account is `deepseek:https://api.deepseek.com`.
- [ ] Run `cargo test -p zar-ai -p zar-app`. Expected: does not compile, `deepseek` missing.
- [ ] Implement. The probe asks with `think: false`.
- [ ] Run again. Expected: PASS. Commit.

### Task 2: Records, story items and bag changes

**Files:** Modify `crates/rules/src/character.rs`, `crates/session/src/{state,tools}.rs`. Test `crates/session/src/tests.rs`.

**Interfaces — Produces:** `Character.story_items: Vec<StoryItem { name, note }>`; `Fact { id: u32, turn: u32, kind: FactKind, text: String, open: bool }`, `FactKind { Promise, Clue, Death, Deal, Enemy, Quest, Other }`; `Chapter { last_turn: u32, text: String }`; `GameState.{facts, chapters, summarized: u32}`; tools `give_item {item, count}`, `give_story_item {name, note}`, `take_item {item, count}`, `remember {kind, text}`, `settle {id}`; events `ItemGained/ItemLost { item, count }`; `apply(state, call, dice, turn: u32)`.

- [ ] Tests: gold is added to the existing pile; an unknown rules item is refused; more than owned cannot be taken; a story item is given once and taken by name whatever the case; limits (gold 50 × level, others 20); facts get ids and the turn number; settling twice is refused; an old save without the new fields loads.
- [ ] Run `cargo test -p zar-session`. Expected: FAIL, tools missing. Implement, run, PASS, commit.

### Task 3: Decide, apply, narrate

**Files:** Create `crates/session/src/decide.rs`. Modify `crates/session/src/{turn,tools,prompt,lib}.rs`, `src-tauri/src/error.rs`. Test `crates/session/tests/turn.rs`, `tests/map.rs`, `src/tests.rs`, `src-tauri/tests/service.rs`.

**Interfaces — Produces:** effect tools carry `when: "always" | "success" | "failure"`; `read {topic: bag|character|map|person|past, query?}`; `resolve {attempt, uses_items, items, people, check: null|{reason, ability, skill?, dc, mode, success, failure}, outcome}`; `TurnError::NoDecision` → code `no_decision`; `run_turn` keeps its signature.

Rules pinned by the spec:
- `give_*`/`take_item` need the bag read; `damage`/`heal` the character; `paint_map`/`place_on_map`/`remove_from_map` the map, unless drawn this turn; `upsert_npc` of a known person needs that person; `resolve` needs the bag when `uses_items`, and every known person it names.
- A refusal for missing reading contains the current record and counts as reading. Reading counts from the next reply on.
- A `resolve` refused for missing reading drops the queued effects and says so.
- People named in the player's text are read in advance.
- `items` must be in the bag or be given this turn. Branch effects without a check are refused.
- A character who dies on the opening death save skips the decide step.

- [ ] Tests: `item_work_needs_the_bag_first`, `reading_counts_from_the_next_reply`, `missing_item_cannot_be_used`, `only_the_rolled_branch_happens`, `branch_effects_need_a_check`, `narrator_has_no_tools_and_no_secrets`, `narrator_does_not_see_the_other_branch`, `deciding_text_is_not_shown`, `asks_once_for_a_missing_decision`, `an_effect_that_became_impossible_is_reported`, plus the existing failure, retry, limit and dying tests moved to the new order.
- [ ] Run `cargo test -p zar-session`. Expected: FAIL. Implement, run `cargo test --workspace`, PASS, commit.

### Task 4: Chapters

**Files:** Create `crates/session/src/chapter.rs`. Modify `turn.rs`, `prompt.rs`. Test `crates/session/tests/chapter.rs`.

- [ ] Tests: `thirty_turns_are_sent_whole`, `turn_31_starts_fresh` (summary asked first; request has the summary, an open promise from turn 5, turns 29 and 30, not turn 28), `failed_summary_does_not_stop_the_game`, `summary_never_sees_secrets`, `deleting_a_chapter_does_not_bring_turns_back`, `past_can_be_searched`.
- [ ] Run, FAIL, implement, `cargo test --workspace`, PASS, commit.

### Task 5: Journal editing and interface

**Files:** Modify `crates/session/src/state.rs` (`JournalEdit`, `edit_journal`, `PlayerView.{facts, chapters}`), `src-tauri/src/{service,commands,lib}.rs`, `src/lib/{api,i18n}.ts`, `src/lib/{Sheet,Events}.svelte`, `src/screens/{Setup,Table}.svelte`. Tests beside them.

**Interfaces — Produces:** `edit_journal(id, edit)` with `edit = {target: "fact", id, text: string|null} | {target: "chapter", index, text: string|null}`; null deletes.

- [ ] Tests: edits are saved and refused during a turn, blank text is refused; Setup starts on DeepSeek, asks only for the key and saves `deepseek-flash`; the journal shows, edits and deletes a record; story items are in the bag; item events are shown.
- [ ] Run `npm test` and `cargo test --workspace`, FAIL, implement, PASS, commit.

### Task 6: Whole app

- [ ] Update `README.md`, `assets/world/poros.md`, the spec's wording where a ruling changed it.
- [ ] `cargo test --workspace`, `cargo clippy --workspace --all-targets`, `npm run check`, `npm test`. Expected: all clean.
- [ ] Look at setup, table, journal and bag at 1200x800 and 900x600. Expected: no overflow, no console errors.
- [ ] `npm run tauri build`; start the program and see the first screen.
