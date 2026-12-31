use vellum_module::{
    AssignedDeck, Assignment, BuiltList, CardFacts, CardRecord, CatalogError, Deck, DeckList,
    DeckRole, Format, IdError, Mode, Modes, ModuleId, Msg, Play, Seat, SeatChoice, SetupInput,
    SplitMix64,
};

fn title() -> Msg {
    Msg::screen_multiplayer()
}

const FIRST: Deck = Deck {
    key: "first",
    title: "First",
    lists: &[DeckList {
        role: DeckRole::Library,
        cards: &[(2, "A")],
    }],
};
const SECOND: Deck = Deck {
    key: "second",
    title: "Second",
    lists: &[DeckList {
        role: DeckRole::Library,
        cards: &[(1, "B")],
    }],
};
const SINGLE: Mode = Mode {
    validate: Some(validate),
    ..Mode::new("single", title, Format::CONSTRUCTED, &[FIRST])
};
const PAIR: Mode = Mode {
    assign: Some(assign),
    ..Mode::new("pair-2", title, Format::CONSTRUCTED, &[FIRST, SECOND])
};

#[test]
fn stable_mode_and_deck_keys_survive_reordering() {
    const REORDERED: Mode = Mode {
        decks: &[SECOND, FIRST],
        ..PAIR
    };
    for modes in [
        Modes::new(&[SINGLE, PAIR]),
        Modes::new(&[REORDERED, SINGLE]),
    ] {
        let modes = modes.unwrap();
        let pair = modes.get("pair-2").unwrap();
        assert_eq!(pair.deck("second"), Some(&SECOND));
        assert!(pair.assign.is_some());
        let single = modes.get("single").unwrap();
        assert_eq!(single.decks, &[FIRST]);
        assert!(single.deck("second").is_none());
        assert!(single.validate.is_some());
        assert!(modes.get("other").is_none());
    }
}

#[test]
fn module_ids_reject_reserved_names_and_ambiguous_spellings() {
    for name in ["constructed", "registry"] {
        assert_eq!(ModuleId::parse(name), Err(IdError::Reserved));
    }
    for name in [
        "", "2x", "Upper", "ü", "-a", "a-", "a--b", "a_b", "../a", "a b",
    ] {
        assert_eq!(ModuleId::parse(name), Err(IdError::Invalid), "{name}");
    }
    assert_eq!(ModuleId::parse("pair-2"), Ok(PAIR.id));
}

#[test]
fn duplicate_mode_and_local_deck_keys_are_rejected() {
    const DUPLICATE: Mode = Mode {
        decks: &[FIRST, SECOND, FIRST],
        ..PAIR
    };
    const INVALID: Mode = Mode {
        decks: &[Deck { key: "", ..FIRST }],
        ..PAIR
    };
    assert_eq!(
        Modes::new(&[PAIR, SINGLE, PAIR]).unwrap_err(),
        CatalogError::DuplicateMode(PAIR.id)
    );
    assert_eq!(
        Modes::new(&[DUPLICATE]).unwrap_err(),
        CatalogError::DuplicateDeck(PAIR.id, "first")
    );
    assert_eq!(
        Modes::new(&[INVALID]).unwrap_err(),
        CatalogError::InvalidDeckKey(PAIR.id, "")
    );
}

struct TestStore;

impl CardFacts for TestStore {
    fn card(&self, name: &str) -> Option<CardRecord> {
        vellum_card_store::STORE.card(name)
    }
}

fn validate(lists: &[DeckList<'_>], facts: &dyn CardFacts) -> Vec<Msg> {
    let mut errors = Vec::new();
    for list in lists {
        if list.role == DeckRole::Sideboard {
            let size: i64 = list.cards.iter().map(|&(n, _)| i64::from(n)).sum();
            if size > Format::MAX_SIDEBOARD as i64 {
                errors.push(Msg::error_deck_sideboard_too_large(0, size));
            }
        }
        for &(_, name) in list.cards {
            if facts.card(name).is_none() {
                errors.push(Msg::error_cause(name));
            }
        }
    }
    errors
}

#[test]
fn validator_returns_every_typed_violation() {
    let check = SINGLE.validate.unwrap();
    let valid = [DeckList {
        role: DeckRole::Library,
        cards: &[(1, "Plains")],
    }];
    assert!(check(&valid, &TestStore).is_empty());
    let lists = [
        FIRST.lists[0],
        DeckList {
            role: DeckRole::Sideboard,
            cards: &[(16, "B")],
        },
    ];
    assert_eq!(
        check(&lists, &TestStore),
        [
            Msg::error_cause("A"),
            Msg::error_deck_sideboard_too_large(0, 16),
            Msg::error_cause("B")
        ]
    );
}

fn assign(input: SetupInput<'_>, _: &dyn CardFacts) -> Result<Vec<Assignment>, Msg> {
    let Some(&("extra", name)) = input.options.first() else {
        return Err(Msg::error_cause("extra"));
    };
    let count = 1 + SplitMix64::new(input.seed).below(4) as u8;
    Ok(vec![
        Assignment {
            seat: input.seats[0].seat,
            deck: AssignedDeck::Offered("second".to_owned()),
        },
        Assignment {
            seat: input.seats[1].seat,
            deck: AssignedDeck::Built(vec![BuiltList {
                role: DeckRole::Library,
                cards: vec![(count, name.to_owned())],
            }]),
        },
    ])
}

#[test]
fn assignment_replaces_a_pick_and_builds_a_list_deterministically() {
    let deal = PAIR.assign.unwrap();
    let input = SetupInput {
        seed: 42,
        play: Play::Room,
        options: &[("extra", "C")],
        seats: &[
            SeatChoice {
                seat: Seat::new(0),
                human: true,
                deck: Some("first"),
            },
            SeatChoice {
                seat: Seat::new(1),
                human: false,
                deck: None,
            },
        ],
        decks: PAIR.decks,
    };
    let assignments = deal(input, &TestStore).unwrap();
    assert_eq!(assignments, deal(input, &TestStore).unwrap());
    assert_eq!(
        assignments[0].deck,
        AssignedDeck::Offered("second".to_owned())
    );
    let AssignedDeck::Built(lists) = &assignments[1].deck else {
        panic!("the second seat should receive a new list");
    };
    assert_eq!(lists[0].cards[0].1, "C");
    assert_eq!(
        deal(
            SetupInput {
                options: &[],
                ..input
            },
            &TestStore
        ),
        Err(Msg::error_cause("extra"))
    );
}
