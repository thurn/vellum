use vellum_module::{
    CardFacts, Color, ColorSet, DeckList, DeckRole, Mode, ModuleMessage, Msg, marked_colors,
    recorded_deck_color_choices,
};
use vellum_module_commander_rules::{MODES, validate_with_color};

const MODE: Mode = MODES[0];
use vellum_module_testing::StoredCardFacts;

struct Deck<'a> {
    commanders: &'a [&'a str],
    list: &'a [(u8, &'a str)],
    companion: Option<&'a str>,
}

fn validate_commander(deck: &Deck<'_>) -> Result<(), Vec<Msg>> {
    validate_commander_with_color(deck, None)
}

fn validate_commander_with_color(deck: &Deck<'_>, color: Option<Color>) -> Result<(), Vec<Msg>> {
    let commanders = deck
        .commanders
        .iter()
        .map(|&name| (1, name))
        .collect::<Vec<_>>();
    let companion = deck.companion.map(|name| (1, name));
    let lists = [
        DeckList {
            role: DeckRole::Commander,
            cards: &commanders,
        },
        DeckList {
            role: DeckRole::Library,
            cards: deck.list,
        },
        DeckList {
            role: DeckRole::Companion,
            cards: companion.as_slice(),
        },
    ];
    let errors = validate_with_color(&lists, &StoredCardFacts, color);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn commander_color_choices(deck: &Deck<'_>) -> ColorSet {
    let leaders = deck
        .commanders
        .iter()
        .map(|name| StoredCardFacts.card(name).unwrap())
        .collect::<Vec<_>>();
    let library = deck
        .list
        .iter()
        .map(|(_, entry)| {
            let (name, marks) = marked_colors(entry);
            (StoredCardFacts.card(name).unwrap(), marks)
        })
        .collect::<Vec<_>>();
    recorded_deck_color_choices(&leaders, &library)
}

/// A commander (mono-white) and `rest`, topped up to 100 cards with Plains.
fn deck_of(commander: &str, rest: &[(u8, &str)]) -> Result<(), Vec<Msg>> {
    let others: u8 = rest.iter().map(|&(n, _)| n).sum();
    let mut list = rest.to_vec();
    list.push((99 - others, "Plains"));
    validate_commander(&Deck {
        commanders: &[commander],
        list: &list,
        companion: None,
    })
}

fn messages(result: Result<(), Vec<Msg>>) -> Vec<ModuleMessage<String>> {
    result
        .unwrap_err()
        .into_iter()
        .map(|msg| {
            let Msg::Module(message) = msg else {
                panic!("expected a module message")
            };
            assert_eq!(message.module, MODE.id.as_str());
            *message
        })
        .collect()
}

fn rules(result: Result<(), Vec<Msg>>) -> Vec<String> {
    messages(result)
        .into_iter()
        .map(|message| {
            let mut parts = message.id.strip_prefix("rule-").unwrap().split('-');
            format!("{}.{}", parts.next().unwrap(), parts.next().unwrap())
        })
        .collect()
}

#[test]
fn a_legal_deck_passes() {
    let rest = [(1, "Sol Ring"), (1, "Swords to Plowshares")];
    assert_eq!(deck_of("Adeline, Resplendent Cathar", &rest), Ok(()));
}

#[test]
fn a_companion_stands_outside_the_100_in_the_commanders_colors() {
    let list = [(99, "Plains")];
    let with = |companion| {
        validate_commander(&Deck {
            commanders: &["Adeline, Resplendent Cathar"],
            list: &list,
            companion: Some(companion),
        })
    };
    assert_eq!(rules(with("Lurrus of the Dream-Den")), ["903.5c"]);
    assert_eq!(rules(with("Sol Ring")), ["702.139a"]);
    assert_eq!(
        validate_commander(&Deck {
            commanders: &["Kambal, Consul of Allocation"],
            list: &[(99, "Plains")],
            companion: Some("Lurrus of the Dream-Den"),
        }),
        Ok(())
    );
}

#[test]
fn too_few_cards_break_903_5a() {
    let list = [(10, "Plains")];
    let deck = Deck {
        commanders: &["Adeline, Resplendent Cathar"],
        list: &list,
        companion: None,
    };
    assert_eq!(rules(validate_commander(&deck)), ["903.5a"]);
}

#[test]
fn a_duplicate_nonbasic_breaks_903_5b() {
    let rest = [(2, "Sol Ring")];
    assert_eq!(
        rules(deck_of("Adeline, Resplendent Cathar", &rest)),
        ["903.5b"]
    );
}

#[test]
fn an_off_color_card_breaks_903_5c() {
    let rest = [(1, "Counterspell")];
    assert_eq!(
        rules(deck_of("Adeline, Resplendent Cathar", &rest)),
        ["903.5c"]
    );
}

#[test]
fn an_off_color_basic_breaks_903_5c_and_903_5d() {
    let rest = [(1, "Island")];
    assert_eq!(
        rules(deck_of("Adeline, Resplendent Cathar", &rest)),
        ["903.5c", "903.5d"]
    );
}

#[test]
fn a_commander_that_is_not_legendary_breaks_903_3() {
    assert_eq!(rules(deck_of("Savannah Lions", &[])), ["903.3"]);
}

#[test]
fn a_card_that_says_it_can_be_your_commander_leads_a_deck() {
    // CR 903.3a. Teferi is a blue planeswalker, so the rest of the deck is Islands.
    let list = [(99, "Island")];
    let deck = Deck {
        commanders: &["Teferi, Temporal Archmage"],
        list: &list,
        companion: None,
    };
    assert_eq!(validate_commander(&deck), Ok(()));
}

#[test]
fn every_commander_deck_is_legal() {
    assert_eq!(MODE.decks.len(), 4);
    let validate = MODE.validate.unwrap();
    for deck in MODE.decks {
        let errors = validate(deck.lists, &StoredCardFacts);
        assert!(errors.is_empty(), "{}: {errors:?}", deck.key);
    }
}

#[test]
fn a_planeswalker_that_is_a_creature_off_the_battlefield_leads_a_deck() {
    // Grist is a 1/1 Insect creature while it is in the deck.
    let list = [(99, "Swamp")];
    let deck = Deck {
        commanders: &["Grist, the Hunger Tide"],
        list: &list,
        companion: None,
    };
    assert_eq!(validate_commander(&deck), Ok(()));
}

#[test]
fn devoid_leaves_the_color_identity_alone() {
    // Both cards are colorless by devoid and have a red or green mana cost.
    for card in ["Eldrazi Linebreaker", "Sowing Mycospawn"] {
        assert_eq!(
            rules(deck_of("Adeline, Resplendent Cathar", &[(1, card)])),
            ["903.5c"]
        );
    }
}

#[test]
fn both_faces_count_toward_color_identity() {
    // Tamiyo's front face is blue, and its back face is blue and green.
    let list = [(1, "Tamiyo, Inquisitive Student"), (98, "Island")];
    let deck = Deck {
        commanders: &["Teferi, Temporal Archmage"],
        list: &list,
        companion: None,
    };
    assert_eq!(rules(validate_commander(&deck)), ["903.5c"]);
    let valakut = [(1, "Valakut Awakening")];
    assert_eq!(
        rules(deck_of("Adeline, Resplendent Cathar", &valakut)),
        ["903.5c"]
    );
    // Gwen Stacy's front face is red, and Ghost-Spider is green, white and blue.
    let gwen = [(1, "Gwen Stacy")];
    assert_eq!(
        rules(deck_of("Adeline, Resplendent Cathar", &gwen)),
        ["903.5c"]
    );
}

/// The rules a deck led by `commanders` breaks, whose other cards are `others` basic lands
/// named `basic`.
fn led_by(commanders: &[&str], others: u8, basic: &str) -> Vec<String> {
    let result = validate_commander(&Deck {
        commanders,
        list: &[(others, basic)],
        companion: None,
    });
    result.map_or_else(|errors| rules(Err(errors)), |()| Vec::new())
}

const NONE: [&str; 0] = [];

#[test]
fn each_partner_ability_pairs_its_own_cards() {
    let pairs = [
        ("Ravos, Soultender", "Tana, the Bloodsower"),
        ("Pir, Imaginative Rascal", "Toothy, Imaginary Friend"),
        ("Gut, True Soul Zealot", "Raised by Giants"),
        // Both cards are red.
        ("Gut, True Soul Zealot", "Guild Artisan"),
        ("Clara Oswald", "The Eighth Doctor"),
        ("Abby, Merciless Soldier", "Ellie, Brick Master"),
        ("Will the Wise", "Eleven, the Mage"),
    ];
    for (a, b) in pairs {
        assert_eq!(led_by(&[a, b], 98, "Wastes"), NONE, "{a} and {b}");
        assert_eq!(led_by(&[b, a], 98, "Wastes"), NONE, "{b} and {a}");
    }
}

#[test]
fn different_partner_abilities_do_not_combine() {
    let pairs = [
        // Partner beside partner with, choose a Background, or no partner ability.
        ("Ravos, Soultender", "Pir, Imaginative Rascal"),
        ("Ravos, Soultender", "Gut, True Soul Zealot"),
        ("Ravos, Soultender", "Griselbrand"),
        // Partner with another card's name.
        ("Pir, Imaginative Rascal", "Amy Pond"),
        // Two different "partner—[text]" abilities.
        ("Abby, Merciless Soldier", "Will the Wise"),
        // A Doctor's companion beside another one.
        ("Clara Oswald", "Amy Pond"),
        ("Gut, True Soul Zealot", "Ganax, Astral Hunter"),
    ];
    for (a, b) in pairs {
        assert_eq!(led_by(&[a, b], 98, "Wastes"), ["702.124"], "{a} and {b}");
    }
}

#[test]
fn a_background_leads_only_beside_choose_a_background() {
    assert_eq!(led_by(&["Raised by Giants"], 99, "Wastes"), ["903.3"]);
    assert_eq!(
        led_by(&["Ravos, Soultender", "Raised by Giants"], 98, "Wastes"),
        ["903.3", "702.124"]
    );
}

#[test]
fn two_commanders_leave_room_for_98_cards_of_their_combined_colors() {
    let pair = ["Gut, True Soul Zealot", "Raised by Giants"];
    assert_eq!(led_by(&pair, 98, "Mountain"), NONE);
    assert_eq!(led_by(&pair, 98, "Forest"), NONE);
    assert_eq!(led_by(&pair, 98, "Island"), ["903.5c", "903.5d"]);
    assert_eq!(led_by(&pair, 99, "Forest"), ["903.5a"]);
}

#[test]
fn a_deck_has_one_or_two_different_commanders() {
    let ravos = "Ravos, Soultender";
    assert_eq!(led_by(&[], 100, "Wastes"), ["903.3"]);
    assert_eq!(led_by(&[ravos, ravos], 98, "Wastes"), ["903.5b"]);
    let three = [ravos, "Tana, the Bloodsower", "Ishai, Ojutai Dragonspeaker"];
    assert_eq!(led_by(&three, 97, "Wastes"), ["702.124g"]);
}

#[test]
fn a_card_that_says_so_may_be_in_a_deck_up_to_nine_times() {
    let with = |nazgul: u8| {
        let list = [(nazgul, "Nazgûl"), (99 - nazgul, "Swamp")];
        validate_commander(&Deck {
            commanders: &["Gríma Wormtongue"],
            list: &list,
            companion: None,
        })
    };
    assert_eq!(with(9), Ok(()));
    assert_eq!(rules(with(10)), ["903.5b"]);
}

/// A 100-card deck led by `commander`, filled out with `filler`.
fn rulebreaker_deck(commander: &str, rest: &[(u8, &str)], filler: &str) -> Result<(), Vec<Msg>> {
    let others: u8 = rest.iter().map(|&(n, _)| n).sum();
    let mut list = rest.to_vec();
    list.push((99 - others, filler));
    validate_commander(&Deck {
        commanders: &[commander],
        list: &list,
        companion: None,
    })
}

#[test]
fn rulebreaker_any_lands_exempts_lands_only() {
    let commander = "Grizzlegom, Hurloon Hero";
    assert_eq!(
        rulebreaker_deck(
            commander,
            &[(1, "Hallowed Fountain"), (1, "Plains")],
            "Forest"
        ),
        Ok(())
    );
    assert_eq!(
        rules(rulebreaker_deck(
            commander,
            &[(1, "Counterspell")],
            "Forest"
        )),
        ["903.5c"]
    );
}

#[test]
fn rulebreaker_creatures_mv_7_or_greater_and_basic_lands() {
    let commander = "Maular, the Next Evolution";
    assert_eq!(
        rulebreaker_deck(commander, &[(1, "Griselbrand"), (1, "Swamp")], "Forest"),
        Ok(())
    );
    assert_eq!(
        rules(rulebreaker_deck(
            commander,
            &[(1, "Consecrated Sphinx")],
            "Forest"
        )),
        ["903.5c"]
    );
}

#[test]
fn rulebreaker_subtype_and_basic_lands() {
    // Angel (white commander with black Angel and Swamp).
    assert_eq!(
        rulebreaker_deck(
            "Seluma, Light of Aysen",
            &[(1, "Desolation Angel"), (1, "Swamp")],
            "Plains"
        ),
        Ok(())
    );
    assert_eq!(
        rules(rulebreaker_deck(
            "Seluma, Light of Aysen",
            &[(1, "Consecrated Sphinx")],
            "Plains"
        )),
        ["903.5c"]
    );

    // Aura (red planeswalker commander with white Aura and Plains).
    assert_eq!(
        rulebreaker_deck(
            "The Unluckiest Planeswalker",
            &[(1, "Pacifism"), (1, "Plains")],
            "Mountain"
        ),
        Ok(())
    );
    assert_eq!(
        rules(rulebreaker_deck(
            "The Unluckiest Planeswalker",
            &[(1, "Consecrated Sphinx")],
            "Mountain"
        )),
        ["903.5c"]
    );

    // Phyrexian (black commander with white Phyrexian and Plains).
    assert_eq!(
        rulebreaker_deck(
            "Valko Indorian",
            &[(1, "Elesh Norn, Grand Cenobite"), (1, "Plains")],
            "Swamp"
        ),
        Ok(())
    );
    assert_eq!(
        rules(rulebreaker_deck(
            "Valko Indorian",
            &[(1, "Consecrated Sphinx")],
            "Swamp"
        )),
        ["903.5c"]
    );
}

#[test]
fn rulebreaker_artifact_creatures_equipment_and_basic_lands() {
    let commander = "The Everforger";
    assert_eq!(
        rulebreaker_deck(
            commander,
            &[(1, "Baleful Strix"), (1, "Embercleave"), (1, "Island"),],
            "Wastes"
        ),
        Ok(())
    );
    assert_eq!(
        rules(rulebreaker_deck(
            commander,
            &[(1, "The Great Henge")],
            "Wastes"
        )),
        ["903.5c"]
    );
}

#[test]
fn rulebreaker_instant_sorcery_one_extra_color_and_basic_lands() {
    let commander = "Tolabow, Loch Rascal";
    assert_eq!(
        rulebreaker_deck(
            commander,
            &[(1, "Lightning Bolt"), (1, "Mountain")],
            "Island"
        ),
        Ok(())
    );
    assert_eq!(
        rules(rulebreaker_deck(
            commander,
            &[(1, "Lightning Bolt"), (1, "Swords to Plowshares")],
            "Island"
        )),
        ["903.5c"]
    );
    assert_eq!(
        rules(rulebreaker_deck(
            commander,
            &[(1, "Savannah Lions")],
            "Island"
        )),
        ["903.5c"]
    );
}

#[test]
fn rulebreaker_no_maximum_deck_size() {
    let commander = "Whtz, the Bibliophile";
    let deck_of_size = |lands: u8| {
        validate_commander(&Deck {
            commanders: &[commander],
            list: &[(lands, "Plains")],
            companion: None,
        })
    };
    assert_eq!(deck_of_size(199), Ok(()));
    assert_eq!(rules(deck_of_size(98)), ["903.5a"]);
}

/// A deck of 98 basic lands named `basic` led by Clara Oswald and `doctor`.
fn clara_and(doctor: &'static str, basic: &'static str, chosen: Option<Color>) -> Vec<String> {
    let result = validate_commander_with_color(
        &Deck {
            commanders: &["Clara Oswald", doctor],
            list: &[(98, basic)],
            companion: None,
        },
        chosen,
    );
    result
        .err()
        .map_or_else(Vec::new, |errors| rules(Err(errors)))
}

/// CR 903.4b: the color chosen for Clara Oswald joins the color identity of her Doctor, and no
/// other color does.
#[test]
fn a_chosen_color_joins_the_combined_color_identity() {
    // The Sixth Doctor is green and blue.
    let doctor = "The Sixth Doctor";
    assert_eq!(clara_and(doctor, "Island", None), [""; 0]);
    assert_eq!(clara_and(doctor, "Mountain", None), ["903.5c", "903.5d"]);
    assert_eq!(clara_and(doctor, "Mountain", Some(Color::Red)), [""; 0]);
    assert_eq!(
        clara_and(doctor, "Mountain", Some(Color::Black)),
        ["903.5c", "903.5d"]
    );
}

/// Barbara Wright has doctor's companion as Clara Oswald has, but her color is not chosen.
#[test]
fn a_commander_that_asks_for_no_color_has_none_chosen() {
    let deck = Deck {
        commanders: &["Barbara Wright"],
        list: &[(99, "Plains")],
        companion: None,
    };
    assert_eq!(validate_commander_with_color(&deck, None), Ok(()));
    assert_eq!(
        rules(validate_commander_with_color(&deck, Some(Color::Red))),
        ["903.4b"]
    );
    assert_eq!(commander_color_choices(&deck), ColorSet::EMPTY);
}

/// The colors offered for Clara Oswald are those that leave her deck legal: the one color of a
/// card outside her Doctor's identity, or any color if there is no such card.
#[test]
fn the_colors_offered_leave_the_deck_legal() {
    let choices = |list| {
        commander_color_choices(&Deck {
            commanders: &["Clara Oswald", "The Sixth Doctor"],
            list,
            companion: None,
        })
    };
    assert_eq!(
        choices(&[(97, "Island"), (1, "Swords to Plowshares")]),
        [Color::White].into_iter().collect()
    );
    assert_eq!(choices(&[(98, "Island")]), Color::ALL.into_iter().collect());
    // A deck too small to be legal still offers the colors its cards need.
    assert_eq!(
        choices(&[(5, "Mountain")]),
        [Color::Red].into_iter().collect()
    );
}

/// CR 207.5: a circled color is part of the card's color identity, so it must be the commander's.
#[test]
fn marked_colors_count_toward_color_identity() {
    let marked = |entry| deck_of("Kambal, Consul of Allocation", &[(1, entry)]);
    assert_eq!(marked("Cryptic Spires [WB]"), Ok(()));
    assert_eq!(rules(marked("Cryptic Spires [WU]")), ["903.5c"]);
    assert_eq!(rules(marked("Cryptic Spires [W]")), ["207.5"]);
    assert_eq!(rules(marked("Cryptic Spires")), ["207.5"]);
    assert_eq!(rules(marked("Sol Ring [WB]")), ["207.5"]);
    assert_eq!(
        messages(marked("Cryptic Spires [WW]"))[0].id,
        "unknown-card"
    );
}

#[test]
fn the_validator_returns_independent_typed_errors_together() {
    use vellum_module::Arg;

    let lists = [
        DeckList {
            role: DeckRole::Commander,
            cards: &[(1, "Unknown Leader")],
        },
        DeckList {
            role: DeckRole::Library,
            cards: &[(2, "Sol Ring"), (1, "Unknown Card")],
        },
        DeckList {
            role: DeckRole::Companion,
            cards: &[(1, "Unknown Companion")],
        },
    ];
    let errors = messages(Err(MODE.validate.unwrap()(&lists, &StoredCardFacts)));
    assert_eq!(
        errors.iter().map(|msg| msg.id.as_str()).collect::<Vec<_>>(),
        [
            "unknown-commander",
            "rule-903-5a-too-small",
            "rule-903-5b-repeated",
            "unknown-card",
            "unknown-companion"
        ]
    );
    assert_eq!(errors[2].args, [("name".to_owned(), Arg::from("Sol Ring"))]);
}

#[test]
fn commander_reports_extra_companions_and_their_individual_violations() {
    let lists = [
        DeckList {
            role: DeckRole::Commander,
            cards: &[(1, "Adeline, Resplendent Cathar")],
        },
        DeckList {
            role: DeckRole::Library,
            cards: &[(99, "Plains")],
        },
        DeckList {
            role: DeckRole::Companion,
            cards: &[(1, "Lurrus of the Dream-Den"), (1, "Sol Ring")],
        },
    ];
    assert_eq!(
        messages(Err(MODE.validate.unwrap()(&lists, &StoredCardFacts)))
            .into_iter()
            .map(|msg| msg.id)
            .collect::<Vec<_>>(),
        [
            "rule-702-139a-too-many-companions",
            "rule-903-5c-identity",
            "rule-702-139a-no-companion"
        ]
    );
}
