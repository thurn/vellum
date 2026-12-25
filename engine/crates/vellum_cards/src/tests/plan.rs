//! What a card's plan ([`vellum_cards::derive::plan`]) changes with. The `card-scenarios`
//! checks are rerun by it.

use vellum_card::prelude::*;
use vellum_cards::derive;
use vellum_engine::CardTable;

use crate::{CARDS, names};

/// The digest of the plan of `name` with `changed` in place of the card of its name.
fn digest(name: &str, changed: &'static [&'static CardDef]) -> String {
    let cards = Box::leak(Box::new(CardTable::overriding(&CARDS, changed)));
    let planned = derive::plan_with(cards, CARDS.get(name).expect("an implemented card"));
    planned.expect("a plan").digest
}

/// Murder destroys Juggernaut in its generated scenarios, and Cloud Pirates is in none.
#[test]
fn a_plan_changes_with_the_cards_its_scenarios_hold_and_no_others() {
    static JUGGERNAUT: CardDef = Face::EMPTY
        .named(names::JUGGERNAUT)
        .types(Types::ARTIFACT.union(Types::CREATURE))
        .cost(mana("{4}"))
        .power_toughness(5, 4)
        .card();
    static PIRATES: CardDef = Face::EMPTY
        .named(names::CLOUD_PIRATES)
        .types(Types::CREATURE)
        .cost(mana("{U}"))
        .power_toughness(2, 2)
        .card();
    static HELD: &[&CardDef] = &[&JUGGERNAUT];
    static OTHER: &[&CardDef] = &[&PIRATES];

    let before = digest(names::MURDER, &[]);
    assert_eq!(before, digest(names::MURDER, OTHER));
    assert_ne!(before, digest(names::MURDER, HELD));
}

/// A game with Gisela, the Broken Blade holds the card it melds into, which no position names.
#[test]
fn a_plan_changes_with_the_card_a_meld_card_becomes() {
    static BRISELA: CardDef = Face::EMPTY
        .named(names::BRISELA_VOICE_OF_NIGHTMARES)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .card();
    static MELDED: &[&CardDef] = &[&BRISELA];

    let gisela = names::GISELA_THE_BROKEN_BLADE;
    assert_ne!(digest(gisela, &[]), digest(gisela, MELDED));
}

/// The stages of the generator that depend on what earlier openings showed bring in no card that
/// the plan lacks, such as the one that spends a Treasure's mana.
#[test]
fn a_plan_holds_every_card_the_scenarios_start_with() {
    for name in [
        names::GISELA_THE_BROKEN_BLADE,
        names::DIRE_FLEET_HOARDER,
        names::GLORIOUS_ANTHEM,
        names::MURDER,
    ] {
        let def = CARDS.get(name).expect("an implemented card");
        let generated = vellum_scenario::without_engine_checks(|| derive::for_card(def));
        assert!(!generated.scenarios.is_empty(), "{name}");
        assert_eq!(derive::unplanned(def, &generated.scenarios), [""; 0]);
    }
}
