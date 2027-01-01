#[path = "../../src/wire_fingerprint.rs"]
mod wire_fingerprint;
#[path = "../../wire_schema.rs"]
mod wire_schema;

fn fingerprint(source: &str) -> u64 {
    wire_schema::fingerprint(0xcbf2_9ce4_8422_2325, source).unwrap()
}

#[test]
fn serde_names_and_types_affect_the_wire_fingerprint() {
    let action = r#"#[derive(Serialize, Deserialize)]
        enum Action { Draw { #[serde(rename = "seat")] player: u8 } }"#;
    let baseline = fingerprint(action);
    assert_ne!(
        fingerprint(&action.replace("\"seat\"", "\"player\"")),
        baseline
    );
    assert_ne!(fingerprint(&action.replace("u8", "u32")), baseline);
}

#[test]
fn documentation_and_trailing_derive_commas_do_not_affect_the_wire_fingerprint() {
    let documented = r"//! Module docs.
        #[derive(Serialize, Deserialize,)]
        enum Message {
            /// Variant docs.
            Update(u32),
        }";
    let rust = "#[derive(Serialize, Deserialize)] enum Message { Update(u32), }";
    assert_eq!(fingerprint(documented), fingerprint(rust));
}

#[test]
fn the_wire_hash_covers_additional_definitions() {
    use vellum_protocol::{WIRE_HASH, wire_hash};

    assert_eq!(WIRE_HASH.len(), 16);
    assert!(WIRE_HASH.bytes().all(|byte| byte.is_ascii_hexdigit()));
    assert_eq!(wire_hash(&[]), WIRE_HASH);
    assert_ne!(wire_hash(&["action"]), WIRE_HASH);
    assert_ne!(
        wire_hash(&["action", "look"]),
        wire_hash(&["action", "log"])
    );
    assert_ne!(wire_hash(&["act", "ion"]), wire_hash(&["action"]));
}

#[test]
fn each_prompt_purpose_round_trips_as_its_name() {
    use vellum_messages::Msg;
    use vellum_protocol::prompt::{PartName, PromptView, Purpose, ShapeBody, Words};

    for &purpose in Purpose::ALL {
        let view = PromptView {
            revision: 0,
            purpose,
            part: PartName::Pick,
            title: Msg::default(),
            subtitle: Msg::default(),
            words: Words::default(),
            count: None,
            about: Vec::new(),
            about_ability: None,
            about_player: None,
            from: None,
            tray_groups: Vec::new(),
            marks: Vec::new(),
            unmarked_clicks: Vec::new(),
            previews: Vec::new(),
            combat_shares: Vec::new(),
            buttons: Vec::new(),
            body: ShapeBody::Candidates,
        };
        let json = serde_json::to_value(&view).unwrap();
        assert_eq!(json["purpose"], purpose.name());
        assert_eq!(
            serde_json::from_value::<PromptView>(json).unwrap().purpose,
            purpose
        );
    }
}

/// A prompt view as the session wrote it when its wording was plain strings, as recordings made
/// then hold it, reads back with each string as a literal message.
#[test]
fn a_prompt_view_with_plain_strings_reads_as_literals() {
    use vellum_messages::Msg;
    use vellum_protocol::prompt::{PromptView, ShapeBody};

    let json = r#"{
        "revision": 2,
        "purpose": "search",
        "part": "pick",
        "title": "Choose a color",
        "subtitle": "Click an option below to select it.",
        "words": {
            "confirm": "Done", "counted": "Find {picked}/{of}", "decline": "Find Nothing",
            "yes": "", "no": "", "auto": "Auto Pay", "cancel": "Cancel",
            "piles": ["Bottom", "Top"]
        },
        "count": null,
        "about": [],
        "from": null,
        "marks": [],
        "buttons": [{
            "id": {"kind": "decline"}, "label": "Next", "caption": "To Main 2",
            "enabled": true, "primary": true
        }],
        "body": {"shape": "catalog", "entries": ["White", "Blue"], "chosen": 1}
    }"#;
    let view: PromptView = serde_json::from_str(json).unwrap();
    assert_eq!(view.title, Msg::literal("Choose a color"));
    assert_eq!(
        view.subtitle,
        Msg::literal("Click an option below to select it.")
    );
    assert_eq!(view.words.counted, Msg::literal("Find {picked}/{of}"));
    assert_eq!(view.words.yes, Msg::default());
    assert_eq!(
        view.words.piles,
        [Msg::literal("Bottom"), Msg::literal("Top")]
    );
    assert_eq!(view.buttons[0].label, Msg::literal("Next"));
    assert_eq!(view.buttons[0].caption, Msg::literal("To Main 2"));
    let ShapeBody::Catalog { entries, .. } = &view.body else {
        panic!("a catalog: {:?}", view.body);
    };
    assert_eq!(entries, &[Msg::literal("White"), Msg::literal("Blue")]);
    assert_eq!(
        view.to_string().lines().next(),
        Some("pick search: Choose a color")
    );

    // An empty subtitle stays off the wire, as it did when it was a string.
    let mut quiet = view;
    quiet.subtitle = Msg::default();
    let written = serde_json::to_value(&quiet).unwrap();
    assert!(written.get("subtitle").is_none(), "{written}");
}

/// A cost that carries a word, as beholding a Dragon does, is written with the rest of a spell
/// as it was announced.
#[test]
fn a_script_names_what_was_beheld_to_cast_a_spell() {
    use vellum_protocol::protocol::{ObjectId, PaidCost, StackItem};
    use vellum_protocol::script::{Act, Fact, Script, Step, Subject};

    let item = StackItem::Spell {
        slot: ObjectId(7),
        targets: Vec::new(),
        x: Some(0),
        paid: vec![
            PaidCost::Kicker,
            PaidCost::Beheld {
                what: "Dragon".into(),
            },
        ],
        taps_to_pay: None,
        count: 1,
    };
    let subject = Subject::Object { slot: ObjectId(7) };
    let script = Script {
        reset: None,
        beats: vec![vec![Step {
            act: Act::Set {
                fact: Fact::Item { subject, item },
            },
            cause: None,
        }]],
        timing: Vec::new(),
    };
    let text = script.to_string();
    assert!(text.ends_with("#7 kicker beheld Dragon\n"), "{text}");
}

mod mode_selection;
mod multiplayer;
mod shortcut;
mod side;
mod stops;

/// A request from before `StartRequest::deck` existed names no deck, and plays a random one.
#[test]
fn a_start_request_with_no_deck_names_the_random_deck() {
    let request: vellum_protocol::StartRequest =
        serde_json::from_str(r#"{"agent":"greedy","seed":7}"#).unwrap();
    assert_eq!(request.deck, vellum_protocol::RANDOM_DECK);
}

#[test]
fn start_mode_normalizes_legacy_and_current_requests() {
    use vellum_protocol::{
        CONSTRUCTED_MODE, DANDAN_MODE, DECKS, ModuleCompatibility, StartRequest,
    };

    let legacy: StartRequest =
        serde_json::from_str(r#"{"agent":"greedy","deck":"forgetful-fish"}"#).unwrap();
    let current: StartRequest = serde_json::from_str(
        r#"{"agent":"greedy","deck":"forgetful-fish","mode":{"id":"dandan",
        "options":{"variant":"classic"},"module":{"saveVersion":2,"fingerprint":"test-build"}}}"#,
    )
    .unwrap();
    let mode = current.normalized_mode(&DECKS).unwrap();
    assert_eq!(mode.id, DANDAN_MODE);
    assert_eq!(legacy.normalized_mode(&DECKS).unwrap().id, mode.id);
    assert_eq!(mode.options["variant"], "classic");
    assert_eq!(
        mode.module,
        Some(ModuleCompatibility {
            save_version: 2,
            fingerprint: "test-build".into(),
        })
    );
    let encoded = serde_json::to_string(&current).unwrap();
    assert_eq!(
        serde_json::from_str::<StartRequest>(&encoded).unwrap(),
        current
    );

    let random: StartRequest = serde_json::from_str(r#"{"agent":"greedy"}"#).unwrap();
    assert_eq!(random.normalized_mode(&DECKS).unwrap().id, CONSTRUCTED_MODE);
}

#[test]
fn start_mode_rejects_unknown_ids_conflicts_and_duplicate_options() {
    use vellum_protocol::{DECKS, ModeError, StartRequest};

    let parse = |json| serde_json::from_str::<StartRequest>(json).unwrap();
    assert_eq!(
        parse(r#"{"agent":"greedy","mode":{"id":"missing"}}"#).normalized_mode(&DECKS),
        Err(ModeError::UnknownMode("missing".into()))
    );
    assert_eq!(
        parse(
            r#"{"agent":"greedy","deck":"forgetful-fish","format":"commander",
            "mode":{"id":"dandan"}}"#
        )
        .normalized_mode(&DECKS),
        Err(ModeError::ContradictoryMode {
            selected: "dandan".into(),
            legacy: "commander".into(),
        })
    );
    assert_eq!(
        parse(r#"{"agent":"greedy","deck":"forgetful-fish","format":"commander"}"#)
            .normalized_mode(&DECKS),
        Err(ModeError::UnknownDeck("forgetful-fish".into()))
    );
    let error = serde_json::from_str::<StartRequest>(
        r#"{"agent":"greedy","mode":{"id":"constructed","options":{"rule":"one","rule":"two"}}}"#,
    )
    .unwrap_err();
    assert!(error.to_string().contains("duplicate option \"rule\""));
}

#[test]
fn start_mode_uses_deck_keys_after_catalog_reordering() {
    use vellum_protocol::{DECKS, ModeError, StartRequest};

    let request: StartRequest =
        serde_json::from_str(r#"{"agent":"greedy","deck":"commander-reki","format":"commander"}"#)
            .unwrap();
    let mode = request.normalized_mode(&DECKS).unwrap();
    let mut reordered = DECKS;
    reordered.reverse();
    let choice = *mode.deck(&DECKS, &request.deck).unwrap();
    assert_eq!(mode.deck(&reordered, &request.deck), Ok(&choice));
    assert_eq!(
        request.normalized_mode(&[choice, choice]),
        Err(ModeError::DuplicateDeck(request.deck))
    );
}

#[test]
fn room_mode_normalizes_both_generations_and_checks_deck_keys() {
    use serde_json::json;
    use vellum_protocol::multiplayer::{Message, RoomView};
    use vellum_protocol::{DANDAN_MODE, DECKS, ModeError};

    let legacy: RoomView = serde_json::from_value(json!({
        "format": "sharedDeck", "invite": "", "you": 0, "state": "gathering", "seats": [{
            "player": {"host":{"name":"Ada"}}, "deck": "forgetful-fish",
            "ready": true, "connected": true
        }]
    }))
    .unwrap();
    let mode = legacy.normalized_mode(&DECKS).unwrap();
    assert_eq!(mode.id, DANDAN_MODE);

    let mut current = RoomView {
        mode: Some(mode.clone()),
        format: String::new(),
        ..legacy
    };
    let message = Message::Welcome {
        seat: 0,
        room: current.clone(),
    };
    let encoded = serde_json::to_value(&message).unwrap();
    assert!(encoded["welcome"]["room"].get("format").is_none());
    assert_eq!(serde_json::from_value::<Message>(encoded).unwrap(), message);
    assert_eq!(current.normalized_mode(&DECKS), Ok(mode));
    current.seats[0].deck = Some(vellum_protocol::RANDOM_DECK.into());
    assert!(matches!(
        current.normalized_mode(&DECKS),
        Err(ModeError::UnknownDeck(_))
    ));
    let mut pod = current.clone();
    pod.mode.as_mut().unwrap().id = vellum_protocol::COMMANDER_FORMAT.to_owned();
    assert_eq!(
        pod.normalized_mode(&DECKS).unwrap().id,
        vellum_protocol::COMMANDER_FORMAT
    );
    current.seats[0].deck = Some("commander-reki".into());
    assert_eq!(
        current.normalized_mode(&DECKS),
        Err(ModeError::UnknownDeck("commander-reki".into()))
    );
}

#[test]
fn multiplayer_hello_module_versions_are_optional() {
    use vellum_protocol::multiplayer::Message;

    let mut hello = serde_json::json!({
        "hello": {
            "wire": "wire",
            "version": null,
            "name": "Bo",
            "attempt": "0f3a9c12",
            "relay": null,
        }
    });
    let legacy: Message = serde_json::from_value(hello.clone()).unwrap();
    assert_eq!(serde_json::to_value(legacy).unwrap(), hello);

    hello["hello"]["modules"] = serde_json::json!({"dandan": "first", "commander": "second"});
    let current: Message = serde_json::from_value(hello.clone()).unwrap();
    let Message::Hello { ref modules, .. } = current else {
        panic!("expected Hello");
    };
    assert_eq!(modules.get("dandan").map(String::as_str), Some("first"));
    assert_eq!(serde_json::to_value(current).unwrap(), hello);
}
