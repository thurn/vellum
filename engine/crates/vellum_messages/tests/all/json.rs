use vellum_messages::{Arg, ModuleMessage, Msg};

fn round_trip(msg: &Msg) -> String {
    let json = serde_json::to_string(msg).unwrap();
    assert_eq!(&serde_json::from_str::<Msg>(&json).unwrap(), msg, "{json}");
    json
}

#[test]
fn a_message_is_its_id_and_an_argument_map() {
    assert_eq!(
        round_trip(&Msg::prompt_discard_cards(2)),
        r#"{"id":"prompt-discard-cards","args":{"count":2}}"#
    );
    assert_eq!(round_trip(&Msg::prompt_pass()), r#"{"id":"prompt-pass"}"#);
}

#[test]
fn nested_messages_text_and_literals_round_trip() {
    round_trip(&Msg::log_dealt(Msg::Literal("Opponent".into())));
    round_trip(&Msg::log_dealt("Opponent"));
    round_trip(&Msg::log_dealt(Msg::log_plays_first(Arg::Number(1))));
    assert_eq!(round_trip(&Msg::Literal("Pass".into())), r#""Pass""#);
}

#[test]
fn a_bare_string_reads_as_a_literal() {
    assert_eq!(
        serde_json::from_str::<Msg>(r#""Discard a card.""#).unwrap(),
        Msg::Literal("Discard a card.".into())
    );
}

#[test]
fn an_unknown_id_is_refused() {
    let error = serde_json::from_str::<Msg>(r#"{"id":"prompt-nothing"}"#).unwrap_err();
    assert!(error.to_string().contains("prompt-nothing"), "{error}");
}

#[test]
fn module_messages_round_trip_through_core_and_local_arguments() {
    let first = ModuleMessage {
        module: "first",
        id: "prompt-pass",
        args: vec![],
    };
    assert_eq!(
        round_trip(&Msg::from(first.clone())),
        r#"{"module":"first","id":"prompt-pass"}"#
    );
    let second = ModuleMessage {
        module: "second",
        id: "prompt-pass",
        args: vec![
            ("local-key", first.into()),
            ("total", 2.into()),
            ("owner", "Ana".into()),
            ("caption", Msg::literal("Caption").into()),
            ("action", Msg::prompt_pass().into()),
        ],
    };
    round_trip(&Msg::error_cause(second));
}

#[test]
fn module_message_names_are_local_even_when_module_comes_last() {
    let json = r#"{"args":{"local-key":2},"id":"prompt-pass","module":"first"}"#;
    let local = serde_json::from_str::<Msg>(json).unwrap();
    assert_eq!(
        local,
        Msg::from(ModuleMessage {
            module: "first",
            id: "prompt-pass",
            args: vec![("local-key", 2.into())],
        })
    );
    let core = r#"{"args":{"local-key":2},"id":"prompt-pass"}"#;
    let error = serde_json::from_str::<Msg>(core).unwrap_err();
    assert!(error.to_string().contains("unknown argument"), "{error}");
    for invalid in [
        r#"{"module":"first","literal":"Pass"}"#,
        r#"{"module":"first","id":"prompt-pass","literal":"Pass"}"#,
        r#"{"module":"","id":"prompt-pass"}"#,
        r#"{"module":"first","module":"second","id":"prompt-pass"}"#,
    ] {
        assert!(serde_json::from_str::<Msg>(invalid).is_err(), "{invalid}");
    }
}
