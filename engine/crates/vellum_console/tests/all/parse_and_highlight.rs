//! Parse and highlight tests: quoting, `#n` and `@id` references, flags, unknown verbs, and
//! bad arguments.

use vellum_console::{
    ObjectRef, ParseError, ParsedArg, Registry, TokenClass, highlight, parse_command, parse_line,
};
use vellum_protocol::protocol::{ObjectId, ZoneName};

use crate::FakeContext;

#[test]
fn parse_quoting_object_refs_and_flags() {
    let reg = Registry::<()>::with_defaults(true);

    let cmd = parse_command(&reg, r#"exile "Necrotic Ooze" --with-rules"#).unwrap();
    assert_eq!(cmd.name, "exile");
    assert_eq!(
        cmd.args,
        vec![ParsedArg::Object(ObjectRef::Name(
            "Necrotic Ooze".to_owned()
        ))]
    );
    assert!(cmd.has_flag("with-rules"));

    let indexed = parse_command(&reg, "tap Island#2").unwrap();
    assert_eq!(
        indexed.args,
        vec![ParsedArg::Object(ObjectRef::Indexed {
            name: "Island".to_owned(),
            index: 2,
        })]
    );

    let by_id = parse_command(&reg, "move @3 graveyard --with-rules").unwrap();
    assert_eq!(
        by_id.args,
        vec![
            ParsedArg::Object(ObjectRef::Id(ObjectId(3))),
            ParsedArg::Zone(ZoneName::Graveyard),
        ]
    );
    assert!(by_id.has_flag("with-rules"));

    let spawn = parse_command(&reg, r#"spawn "Necrotic Ooze" battlefield --for opponent"#).unwrap();
    assert_eq!(spawn.name, "spawn");
    assert_eq!(
        spawn.flag_value("for"),
        Some(&ParsedArg::Player("opponent".to_owned()))
    );

    let rewind = parse_command(&reg, "rewind decision 2 --reroll --reshuffle").unwrap();
    assert_eq!(rewind.name, "rewind decision");
    assert_eq!(rewind.args, vec![ParsedArg::Checkpoint(2)]);
    assert!(rewind.has_flag("reroll"));
    assert!(rewind.has_flag("reshuffle"));
}

#[test]
fn parse_errors_for_unknown_verbs_flags_and_bad_arguments() {
    let reg = Registry::<()>::with_defaults(false);

    assert_eq!(
        parse_command(&reg, "foobar"),
        Err(ParseError::UnknownCommand("foobar".to_owned()))
    );
    assert_eq!(
        parse_command(&reg, "rewind sideways 1"),
        Err(ParseError::UnknownCommand("rewind sideways".to_owned()))
    );
    assert_eq!(
        parse_command(&reg, "exile \"unclosed"),
        Err(ParseError::UnclosedQuote)
    );
    assert_eq!(
        parse_command(&reg, "exile @3 --nope"),
        Err(ParseError::UnknownFlag {
            command: "exile",
            flag: "nope".to_owned(),
        })
    );
    assert_eq!(
        parse_command(&reg, "spawn Island --for"),
        Err(ParseError::MissingFlagValue { flag: "for" })
    );
    assert_eq!(
        parse_command(&reg, "exile"),
        Err(ParseError::MissingArgument {
            command: "exile",
            arg: "object",
        })
    );
    assert!(matches!(
        parse_command(&reg, "exile @notanumber"),
        Err(ParseError::InvalidArgument { .. })
    ));
    assert!(matches!(
        parse_command(&reg, "exile Island#0"),
        Err(ParseError::InvalidArgument { .. })
    ));
    assert!(matches!(
        parse_command(&reg, "life you abc"),
        Err(ParseError::InvalidArgument { .. })
    ));
    assert!(matches!(
        parse_command(&reg, "safe-mode maybe"),
        Err(ParseError::InvalidArgument { .. })
    ));
    assert!(matches!(
        parse_command(&reg, "move @1 limbo"),
        Err(ParseError::InvalidArgument { .. })
    ));
}

#[test]
fn parse_semicolon_chaining_and_bang_bang() {
    let reg = Registry::<()>::with_defaults(false);

    let cmds = parse_line(&reg, r#"tap Island#1; exile "Necrotic Ooze""#, None).unwrap();
    assert_eq!(cmds.len(), 2);
    assert_eq!(cmds[0].name, "tap");
    assert_eq!(cmds[1].name, "exile");

    let repeated = parse_line(&reg, "!!", Some("life you 15")).unwrap();
    assert_eq!(repeated.len(), 1);
    assert_eq!(repeated[0].name, "life");
    assert_eq!(
        repeated[0].args,
        vec![ParsedArg::Player("you".to_owned()), ParsedArg::Int(15)]
    );

    // Semicolon inside quotes does not split commands.
    let quoted_semi = parse_line(&reg, r#"report "a; b""#, None).unwrap();
    assert_eq!(quoted_semi.len(), 1);
    assert_eq!(
        quoted_semi[0].args,
        vec![ParsedArg::Text("a; b".to_owned())]
    );

    // `!!` with no previous command fails cleanly.
    assert_eq!(
        parse_line(&reg, "!!", None),
        Err(ParseError::NoPreviousCommand)
    );
}

#[test]
fn highlight_preserves_text_and_classifies_tokens() {
    let reg = Registry::<()>::with_defaults(true);
    let ctx = FakeContext::default();

    let line = r#"move "Necrotic Ooze" graveyard --with-rules"#;
    let spans = highlight(&reg, line, &ctx);
    let reconstructed: String = spans.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(reconstructed, line);

    let non_plain: Vec<(TokenClass, &str)> = spans
        .iter()
        .filter(|s| s.class != TokenClass::Plain)
        .map(|s| (s.class, s.text.as_str()))
        .collect();
    assert_eq!(
        non_plain,
        vec![
            (TokenClass::Verb, "move"),
            (TokenClass::ObjectRef, "\"Necrotic Ooze\""),
            (TokenClass::Keyword, "graveyard"),
            (TokenClass::Flag, "--with-rules"),
        ]
    );
}

#[test]
fn highlight_marks_unknown_verbs_and_unresolved_args_as_error() {
    let reg = Registry::<()>::with_defaults(true);
    let ctx = FakeContext::default();

    // Unknown verb
    let spans = highlight(&reg, "bogus arg", &ctx);
    assert_eq!(spans[0].class, TokenClass::Error);
    assert_eq!(spans[0].text, "bogus");

    // Known object `#2` vs out-of-range `#3`
    let ok_ref = highlight(&reg, "tap Island#2", &ctx);
    assert_eq!(ok_ref[2].class, TokenClass::ObjectRef);

    let bad_ref = highlight(&reg, "tap Island#3", &ctx);
    assert_eq!(bad_ref[2].class, TokenClass::Error);

    // Known `@3` vs missing `@99`
    let ok_id = highlight(&reg, "tap @3", &ctx);
    assert_eq!(ok_id[2].class, TokenClass::ObjectRef);

    let bad_id = highlight(&reg, "tap @99", &ctx);
    assert_eq!(bad_id[2].class, TokenClass::Error);

    // Unknown flag
    let bad_flag = highlight(&reg, "tap @3 --invalid", &ctx);
    assert_eq!(bad_flag[4].class, TokenClass::Error);

    // Bad integer
    let bad_int = highlight(&reg, "life you xyz", &ctx);
    assert_eq!(bad_int[4].class, TokenClass::Error);

    // Valid integer
    let ok_int = highlight(&reg, "life you 12", &ctx);
    assert_eq!(ok_int[4].class, TokenClass::Number);
}

#[test]
fn highlight_keeps_a_half_typed_command_plain_until_it_cannot_match() {
    let reg = Registry::<()>::with_defaults(true);
    let ctx = FakeContext::default();
    let class_of_first = |line: &str| highlight(&reg, line, &ctx)[0].class;

    // `st` may still become `status`, so it is not drawn as a mistake.
    assert_eq!(class_of_first("st"), TokenClass::Plain);
    // Once the word is finished with a space, or can match nothing, it is an error.
    assert_eq!(class_of_first("st "), TokenClass::Error);
    assert_eq!(class_of_first("stz"), TokenClass::Error);
}

#[test]
fn expand_bang_rejects_expansion_over_64kib() {
    use vellum_console::{MAX_COMMAND_BYTES, ParseError, expand_bang};

    let big_last = "a".repeat(60_000);
    assert_eq!(
        expand_bang("!! !!", Some(&big_last)),
        Err(ParseError::CommandTooLong {
            max_bytes: MAX_COMMAND_BYTES,
        })
    );
    let bomb = "!!".repeat(30_000);
    assert_eq!(
        expand_bang(&bomb, Some(&big_last)),
        Err(ParseError::CommandTooLong {
            max_bytes: MAX_COMMAND_BYTES,
        })
    );
    let exact = "x".repeat(MAX_COMMAND_BYTES);
    assert_eq!(
        expand_bang(&exact, None).expect("exact limit").len(),
        MAX_COMMAND_BYTES
    );
    let over = "x".repeat(MAX_COMMAND_BYTES + 1);
    assert_eq!(
        expand_bang(&over, None),
        Err(ParseError::CommandTooLong {
            max_bytes: MAX_COMMAND_BYTES,
        })
    );
}
