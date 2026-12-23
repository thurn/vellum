use super::{Deck, validate_commander};
use crate::names;

/// A commander (mono-white) and `rest`, topped up to 100 cards with Plains.
fn deck_of(commander: &str, rest: &[(u8, &str)]) -> Result<(), Vec<String>> {
    let others: u8 = rest.iter().map(|&(n, _)| n).sum();
    let mut list = rest.to_vec();
    list.push((99 - others, names::PLAINS));
    validate_commander(&Deck {
        commander,
        list: &list,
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
fn too_few_cards_break_903_5a() {
    let list = [(10, names::PLAINS)];
    let deck = Deck {
        commander: names::ADELINE_RESPLENDENT_CATHAR,
        list: &list,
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
        commander: names::TEFERI_TEMPORAL_ARCHMAGE,
        list: &list,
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
        let commander = named
            .commander
            .expect("a Commander deck names its commander");
        let deck = Deck {
            commander,
            list: named.list,
        };
        assert_eq!(validate_commander(&deck), Ok(()), "{key}");
    }
}

#[test]
fn a_planeswalker_that_is_a_creature_off_the_battlefield_leads_a_deck() {
    // Grist is a 1/1 Insect creature while it is in the deck.
    let list = [(99, names::SWAMP)];
    let deck = Deck {
        commander: names::GRIST_THE_HUNGER_TIDE,
        list: &list,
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
        commander: names::TEFERI_TEMPORAL_ARCHMAGE,
        list: &list,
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
