use super::{
    Color, ColorSet, Deck, commander_color_choices, validate_commander,
    validate_commander_with_color,
};
use crate::names;

/// A commander (mono-white) and `rest`, topped up to 100 cards with Plains.
fn deck_of(commander: &str, rest: &[(u8, &str)]) -> Result<(), Vec<String>> {
    let others: u8 = rest.iter().map(|&(n, _)| n).sum();
    let mut list = rest.to_vec();
    list.push((99 - others, names::PLAINS));
    validate_commander(&Deck {
        commanders: &[commander],
        list: &list,
        companion: None,
    })
}

fn rules(result: Result<(), Vec<String>>) -> Vec<String> {
    result
        .unwrap_err()
        .into_iter()
        .map(|message| message.split(':').next().unwrap().to_owned())
        .collect()
}

#[test]
fn a_legal_deck_passes() {
    let rest = [(1, names::SOL_RING), (1, names::SWORDS_TO_PLOWSHARES)];
    assert_eq!(deck_of(names::ADELINE_RESPLENDENT_CATHAR, &rest), Ok(()));
}

#[test]
fn a_companion_stands_outside_the_100_in_the_commanders_colors() {
    let list = [(99, names::PLAINS)];
    let with = |companion| {
        validate_commander(&Deck {
            commanders: &[names::ADELINE_RESPLENDENT_CATHAR],
            list: &list,
            companion: Some(companion),
        })
    };
    assert_eq!(rules(with(names::LURRUS_OF_THE_DREAM_DEN)), ["903.5c"]);
    assert_eq!(rules(with(names::SOL_RING)), ["702.139a"]);
}

#[test]
fn too_few_cards_break_903_5a() {
    let list = [(10, names::PLAINS)];
    let deck = Deck {
        commanders: &[names::ADELINE_RESPLENDENT_CATHAR],
        list: &list,
        companion: None,
    };
    assert_eq!(rules(validate_commander(&deck)), ["903.5a"]);
}

#[test]
fn a_duplicate_nonbasic_breaks_903_5b() {
    let rest = [(2, names::SOL_RING)];
    assert_eq!(
        rules(deck_of(names::ADELINE_RESPLENDENT_CATHAR, &rest)),
        ["903.5b"]
    );
}

#[test]
fn an_off_color_card_breaks_903_5c() {
    let rest = [(1, names::COUNTERSPELL)];
    assert_eq!(
        rules(deck_of(names::ADELINE_RESPLENDENT_CATHAR, &rest)),
        ["903.5c"]
    );
}

#[test]
fn an_off_color_basic_breaks_903_5c_and_903_5d() {
    let rest = [(1, names::ISLAND)];
    assert_eq!(
        rules(deck_of(names::ADELINE_RESPLENDENT_CATHAR, &rest)),
        ["903.5c", "903.5d"]
    );
}

#[test]
fn a_commander_that_is_not_legendary_breaks_903_3() {
    assert_eq!(rules(deck_of(names::SAVANNAH_LIONS, &[])), ["903.3"]);
}

#[test]
fn a_card_that_says_it_can_be_your_commander_leads_a_deck() {
    // CR 903.3a. Teferi is a blue planeswalker, so the rest of the deck is Islands.
    let list = [(99, names::ISLAND)];
    let deck = Deck {
        commanders: &[names::TEFERI_TEMPORAL_ARCHMAGE],
        list: &list,
        companion: None,
    };
    assert_eq!(validate_commander(&deck), Ok(()));
}

/// Every Commander test-bed deck is legal. The decks arrive with their own tickets, so a key
/// that names none yet is skipped.
#[test]
fn every_commander_deck_is_legal() {
    for key in [
        "commander-adeline",
        "commander-urza",
        "commander-reki",
        "commander-griselbrand",
    ] {
        let Some(named) = crate::decks::named(key) else {
            continue;
        };
        let deck = Deck {
            commanders: named.commanders,
            list: named.list,
            companion: None,
        };
        assert_eq!(validate_commander(&deck), Ok(()), "{key}");
    }
}

#[test]
fn a_planeswalker_that_is_a_creature_off_the_battlefield_leads_a_deck() {
    // Grist is a 1/1 Insect creature while it is in the deck.
    let list = [(99, names::SWAMP)];
    let deck = Deck {
        commanders: &[names::GRIST_THE_HUNGER_TIDE],
        list: &list,
        companion: None,
    };
    assert_eq!(validate_commander(&deck), Ok(()));
}

#[test]
fn devoid_leaves_the_color_identity_alone() {
    // Both cards are colorless by devoid and have a red or green mana cost.
    for card in [names::ELDRAZI_LINEBREAKER, names::SOWING_MYCOSPAWN] {
        assert_eq!(
            rules(deck_of(names::ADELINE_RESPLENDENT_CATHAR, &[(1, card)])),
            ["903.5c"]
        );
    }
}

#[test]
fn both_faces_count_toward_color_identity() {
    // Tamiyo's front face is blue, and its back face is blue and green.
    let list = [(1, names::TAMIYO_INQUISITIVE_STUDENT), (98, names::ISLAND)];
    let deck = Deck {
        commanders: &[names::TEFERI_TEMPORAL_ARCHMAGE],
        list: &list,
        companion: None,
    };
    assert_eq!(rules(validate_commander(&deck)), ["903.5c"]);
    let valakut = [(1, names::VALAKUT_AWAKENING)];
    assert_eq!(
        rules(deck_of(names::ADELINE_RESPLENDENT_CATHAR, &valakut)),
        ["903.5c"]
    );
    // Gwen Stacy's front face is red, and Ghost-Spider is green, white and blue.
    let gwen = [(1, names::GWEN_STACY)];
    assert_eq!(
        rules(deck_of(names::ADELINE_RESPLENDENT_CATHAR, &gwen)),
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
        let list = [(nazgul, names::NAZGUL), (99 - nazgul, names::SWAMP)];
        validate_commander(&Deck {
            commanders: &[names::GRIMA_WORMTONGUE],
            list: &list,
            companion: None,
        })
    };
    assert_eq!(with(9), Ok(()));
    assert_eq!(rules(with(10)), ["903.5b"]);
}

/// A 100-card deck led by `commander`, filled out with `filler`.
fn rulebreaker_deck(commander: &str, rest: &[(u8, &str)], filler: &str) -> Result<(), Vec<String>> {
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
            &[(1, "Hallowed Fountain"), (1, names::PLAINS)],
            names::FOREST
        ),
        Ok(())
    );
    assert_eq!(
        rules(rulebreaker_deck(
            commander,
            &[(1, names::COUNTERSPELL)],
            names::FOREST
        )),
        ["903.5c"]
    );
}

#[test]
fn rulebreaker_creatures_mv_7_or_greater_and_basic_lands() {
    let commander = "Maular, the Next Evolution";
    assert_eq!(
        rulebreaker_deck(
            commander,
            &[(1, "Griselbrand"), (1, names::SWAMP)],
            names::FOREST
        ),
        Ok(())
    );
    assert_eq!(
        rules(rulebreaker_deck(
            commander,
            &[(1, "Consecrated Sphinx")],
            names::FOREST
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
            &[(1, "Desolation Angel"), (1, names::SWAMP)],
            names::PLAINS
        ),
        Ok(())
    );
    assert_eq!(
        rules(rulebreaker_deck(
            "Seluma, Light of Aysen",
            &[(1, "Consecrated Sphinx")],
            names::PLAINS
        )),
        ["903.5c"]
    );

    // Aura (red planeswalker commander with white Aura and Plains).
    assert_eq!(
        rulebreaker_deck(
            "The Unluckiest Planeswalker",
            &[(1, "Pacifism"), (1, names::PLAINS)],
            names::MOUNTAIN
        ),
        Ok(())
    );
    assert_eq!(
        rules(rulebreaker_deck(
            "The Unluckiest Planeswalker",
            &[(1, "Consecrated Sphinx")],
            names::MOUNTAIN
        )),
        ["903.5c"]
    );

    // Phyrexian (black commander with white Phyrexian and Plains).
    assert_eq!(
        rulebreaker_deck(
            "Valko Indorian",
            &[(1, "Elesh Norn, Grand Cenobite"), (1, names::PLAINS)],
            names::SWAMP
        ),
        Ok(())
    );
    assert_eq!(
        rules(rulebreaker_deck(
            "Valko Indorian",
            &[(1, "Consecrated Sphinx")],
            names::SWAMP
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
            &[(1, "Baleful Strix"), (1, "Embercleave"), (1, names::ISLAND),],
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
            &[(1, "Lightning Bolt"), (1, names::MOUNTAIN)],
            names::ISLAND
        ),
        Ok(())
    );
    assert_eq!(
        rules(rulebreaker_deck(
            commander,
            &[(1, "Lightning Bolt"), (1, names::SWORDS_TO_PLOWSHARES)],
            names::ISLAND
        )),
        ["903.5c"]
    );
    assert_eq!(
        rules(rulebreaker_deck(
            commander,
            &[(1, names::SAVANNAH_LIONS)],
            names::ISLAND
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
            list: &[(lands, names::PLAINS)],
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
            commanders: &[names::CLARA_OSWALD, doctor],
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
    let doctor = names::THE_SIXTH_DOCTOR;
    assert_eq!(clara_and(doctor, names::ISLAND, None), [""; 0]);
    assert_eq!(
        clara_and(doctor, names::MOUNTAIN, None),
        ["903.5c", "903.5d"]
    );
    assert_eq!(
        clara_and(doctor, names::MOUNTAIN, Some(Color::Red)),
        [""; 0]
    );
    assert_eq!(
        clara_and(doctor, names::MOUNTAIN, Some(Color::Black)),
        ["903.5c", "903.5d"]
    );
}

/// Barbara Wright has doctor's companion as Clara Oswald has, but her color is not chosen.
#[test]
fn a_commander_that_asks_for_no_color_has_none_chosen() {
    let deck = Deck {
        commanders: &[names::BARBARA_WRIGHT],
        list: &[(99, names::PLAINS)],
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
            commanders: &[names::CLARA_OSWALD, names::THE_SIXTH_DOCTOR],
            list,
            companion: None,
        })
    };
    assert_eq!(
        choices(&[(97, names::ISLAND), (1, names::SWORDS_TO_PLOWSHARES)]),
        [Color::White].into_iter().collect()
    );
    assert_eq!(
        choices(&[(98, names::ISLAND)]),
        Color::ALL.into_iter().collect()
    );
    // A deck too small to be legal still offers the colors its cards need.
    assert_eq!(
        choices(&[(5, names::MOUNTAIN)]),
        [Color::Red].into_iter().collect()
    );
}

/// CR 207.5: a circled color is part of the card's color identity, so it must be the commander's.
#[test]
fn marked_colors_count_toward_color_identity() {
    let marked = |entry| deck_of(names::KAMBAL_CONSUL_OF_ALLOCATION, &[(1, entry)]);
    assert_eq!(marked("Cryptic Spires [WB]"), Ok(()));
    assert_eq!(rules(marked("Cryptic Spires [WU]")), ["903.5c"]);
    assert_eq!(rules(marked("Cryptic Spires [W]")), ["207.5"]);
    assert_eq!(rules(marked("Cryptic Spires")), ["207.5"]);
    assert_eq!(rules(marked("Sol Ring [WB]")), ["207.5"]);
    assert_eq!(
        rules(marked("Cryptic Spires [WW]")),
        ["unknown card Cryptic Spires [WW]"]
    );
}
