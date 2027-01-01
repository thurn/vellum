//! Payments in games whose cards make mana that is restricted, or that remember what made it.

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{ME, P0, P1, Permanent, Resolve, Scenario, TurnStep, Zone};
use vellum_scenario::run;

fn check(scenario: &Scenario) {
    if let Err(failure) = run(&CARDS, scenario) {
        panic!("{}: {failure}", scenario.name);
    }
}

/// Gwenna's mana activates abilities of creature sources. Valiant Veteran's ability exiles the
/// card as a cost, so the mana is paid while the card is still the creature card that the
/// restriction accepted.
#[test]
fn creature_mana_pays_for_an_ability_that_exiles_its_own_card() {
    check(
        &Scenario::new("Valiant Veteran's graveyard ability paid with Gwenna")
            .at(1, P0, TurnStep::PrecombatMain)
            .permanents(
                P0,
                const {
                    &[
                        Permanent::new(names::GWENNA_EYES_OF_GAEA),
                        Permanent::new(names::PLAINS),
                        Permanent::new(names::PLAINS),
                        Permanent::new(names::PLAINS),
                    ]
                },
            )
            .graveyard(P0, &[names::VALIANT_VETERAN])
            .library(P0, &[names::ISLAND])
            .library(P1, &[names::ISLAND])
            .actions(
                const {
                    &[
                        ME.activates(names::VALIANT_VETERAN, 1),
                        Resolve,
                        ME.has(Zone::Exile, names::VALIANT_VETERAN, 1),
                    ]
                },
            ),
    );
}

/// In a game that asks what made mana (Inga and Esika), Ashnod's Altar sacrifices another
/// creature and stays, so no last-known information of the Altar is kept while its controller
/// goes on paying.
#[test]
fn an_outlet_that_stays_keeps_no_last_known_information() {
    check(
        &Scenario::new("Jayemdae Tome paid with Ashnod's Altar beside Inga and Esika")
            .at(1, P0, TurnStep::PrecombatMain)
            .permanents(
                P0,
                const {
                    &[
                        Permanent::new(names::ASHNODS_ALTAR),
                        Permanent::new(names::GRIZZLY_BEARS),
                        Permanent::new(names::HILL_GIANT),
                        Permanent::new(names::INGA_AND_ESIKA),
                    ]
                },
            )
            .hand(P0, &[names::JAYEMDAE_TOME])
            .library(P0, &[names::ISLAND])
            .library(P1, &[names::ISLAND])
            .actions(
                const {
                    &[
                        ME.casts(names::JAYEMDAE_TOME),
                        ME.picks(names::GRIZZLY_BEARS),
                        ME.picks(names::HILL_GIANT),
                        ME.has(Zone::Graveyard, names::GRIZZLY_BEARS, 1),
                        ME.has(Zone::Graveyard, names::HILL_GIANT, 1),
                    ]
                },
            ),
    );
}

/// Inga and Esika ask about the mana spent on a creature spell, so the engine reads the other
/// "whenever you cast" abilities before the spell is on the stack. Akroan Crusader's filters
/// spells by their targets, which such a card has none of.
#[test]
fn a_spell_is_offered_beside_a_trigger_that_filters_by_targets() {
    check(
        &Scenario::new("Grizzly Bears cast beside Akroan Crusader and Inga and Esika")
            .at(1, P0, TurnStep::PrecombatMain)
            .permanents(
                P0,
                const {
                    &[
                        Permanent::new(names::INGA_AND_ESIKA),
                        Permanent::new(names::AKROAN_CRUSADER),
                        Permanent::new(names::FOREST),
                    ]
                },
            )
            .hand(P0, &[names::GRIZZLY_BEARS])
            .library(P0, &[names::ISLAND])
            .library(P1, &[names::ISLAND])
            .actions(
                const {
                    &[
                        ME.casts(names::GRIZZLY_BEARS),
                        Resolve,
                        ME.has(Zone::Battlefield, names::GRIZZLY_BEARS, 1),
                    ]
                },
            ),
    );
}

/// Yavimaya makes Ancient Tomb a Forest, so the Tomb taps for {C}{C} or for {G}. With Eldrazi
/// Temple's restricted mana beside it, Reality Smasher ({4}{C}) needs {C}{C} from each and {G}
/// from Yavimaya.
#[test]
fn a_restricted_source_pays_beside_a_land_with_two_amounts() {
    check(
        &Scenario::new("Reality Smasher paid with Temple, Tomb and Yavimaya")
            .at(1, P0, TurnStep::PrecombatMain)
            .permanents(
                P0,
                const {
                    &[
                        Permanent::new(names::ELDRAZI_TEMPLE),
                        Permanent::new(names::ANCIENT_TOMB),
                        Permanent::new(names::YAVIMAYA_CRADLE_OF_GROWTH),
                    ]
                },
            )
            .hand(P0, &[names::REALITY_SMASHER])
            .library(P0, &[names::ISLAND])
            .library(P1, &[names::ISLAND])
            .actions(
                const {
                    &[
                        ME.casts(names::REALITY_SMASHER),
                        Resolve,
                        ME.has(Zone::Battlefield, names::REALITY_SMASHER, 1),
                    ]
                },
            ),
    );
}
