//! Completion tests: every `ArgKind`, `@id` and `#n` object refs, flags, subverbs, cycling order,
//! and longest-common-prefix.

use vellum_console::{Completer, Item, Registry, longest_common_prefix};

use crate::FakeContext;

#[test]
fn completion_is_offered_for_every_arg_kind() {
    let reg = Registry::<()>::with_defaults(true);
    let completer = Completer::new(&reg);
    let ctx = FakeContext::default();

    // 1. Keyword (`safe-mode on|off`, `version use previous|seed`)
    let kw = completer.complete("safe-mode ", 10, &ctx);
    let kw_texts: Vec<&str> = kw.items.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(kw_texts, vec!["on", "off"]);

    // 2. Int (`life you <Int>`)
    let int_comp = completer.complete("life you ", 9, &ctx);
    assert!(
        !int_comp.items.is_empty(),
        "expected completions for ArgKind::Int"
    );

    // 3. Object (`exile <Object>`, includes hidden objects and `#n` disambiguation)
    let obj = completer.complete("exile ", 6, &ctx);
    let obj_texts: Vec<&str> = obj.items.iter().map(|i| i.text.as_str()).collect();
    assert!(obj_texts.contains(&"Island#1"));
    assert!(obj_texts.contains(&"Island#2"));
    assert!(obj_texts.contains(&"\"Necrotic Ooze\""));
    assert!(obj_texts.contains(&"\"Dark Ritual\""));

    // Object with `@` prefix completes `@id`
    let obj_id = completer.complete("exile @", 7, &ctx);
    let id_texts: Vec<&str> = obj_id.items.iter().map(|i| i.text.as_str()).collect();
    assert!(id_texts.contains(&"@1"));
    assert!(id_texts.contains(&"@3"));
    assert!(id_texts.contains(&"@9"));

    // 4. Player (`board <Player>`)
    let player = completer.complete("board ", 6, &ctx);
    let player_texts: Vec<&str> = player.items.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(player_texts, vec!["you", "opponent"]);

    // 5. Zone (`zone you <Zone>`)
    let zone = completer.complete("zone you g", 10, &ctx);
    assert_eq!(zone.items.len(), 1);
    assert_eq!(zone.items[0].text, "graveyard");
    assert_eq!(zone.replace, 9..10);

    // 6. CounterKind (`counters @3 <CounterKind>`)
    let counter = completer.complete("counters @3 ", 12, &ctx);
    let counter_texts: Vec<&str> = counter.items.iter().map(|i| i.text.as_str()).collect();
    assert!(counter_texts.contains(&"+1/+1"));
    assert!(counter_texts.contains(&"loyalty"));
    assert!(counter_texts.contains(&"\"first strike\""));

    // 7. Candidate (`choose <Candidate>`)
    let choice = completer.complete("choose ", 7, &ctx);
    let choice_texts: Vec<&str> = choice.items.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(
        choice_texts,
        vec!["Pass", "\"Cast Lightning Bolt\"", "\"Play Island\""]
    );

    // 8. Card (`spawn <Card>`)
    let card = completer.complete("spawn Necro", 11, &ctx);
    let card_texts: Vec<&str> = card.items.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(card_texts, vec!["\"Necrotic Ooze\"", "Necropotence"]);

    // 9. Save (`resume <Save>`)
    let save = completer.complete("resume ", 7, &ctx);
    let save_texts: Vec<&str> = save.items.iter().map(|i| i.text.as_str()).collect();
    assert!(save_texts.contains(&"autosave.json"));
    assert!(save_texts.contains(&"\"turn 5 bug.json\""));

    // 10. Checkpoint (`rewind decision <Checkpoint>`, `rewind turn <Checkpoint>`)
    let cp_dec = completer.complete("rewind decision ", 16, &ctx);
    assert_eq!(cp_dec.items.len(), 2);
    assert_eq!(cp_dec.items[0].text, "1");
    assert_eq!(cp_dec.items[1].text, "2");

    let cp_turn = completer.complete("rewind turn ", 12, &ctx);
    assert_eq!(cp_turn.items.len(), 2);

    // 11. Text (`help <Text>` and `fixture <Text>`)
    let help_text = completer.complete("help re", 7, &ctx);
    assert!(
        help_text
            .items
            .iter()
            .any(|i| i.text == "\"rewind decision\"")
    );

    let fix_text = completer.complete("fixture ", 8, &ctx);
    let fix_texts: Vec<&str> = fix_text.items.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(fix_texts, vec!["combat-basic", "stack-triggers"]);
}

#[test]
fn subverb_and_flag_completion() {
    let reg = Registry::<()>::with_defaults(true);
    let completer = Completer::new(&reg);
    let ctx = FakeContext::default();

    let subs = completer.complete("rewind ", 7, &ctx);
    let sub_texts: Vec<&str> = subs.items.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(sub_texts, vec!["decision", "turn"]);

    let flags = completer.complete("move @1 library --", 18, &ctx);
    let flag_texts: Vec<&str> = flags.items.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(flag_texts, vec!["--top", "--bottom", "--with-rules"]);

    let flag_val = completer.complete("spawn Island --for ", 19, &ctx);
    let val_texts: Vec<&str> = flag_val.items.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(val_texts, vec!["you", "opponent"]);
}

#[test]
fn longest_common_prefix_rule() {
    let items = vec![
        Item::new("rewind", ""),
        Item::new("replay", ""),
        Item::new("report", ""),
    ];
    assert_eq!(longest_common_prefix(&items), "re");

    let single = vec![Item::new("status", "")];
    assert_eq!(longest_common_prefix(&single), "status");

    let disjoint = vec![Item::new("alpha", ""), Item::new("beta", "")];
    assert_eq!(longest_common_prefix(&disjoint), "");
}
