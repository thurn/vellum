//! "Cards exiled with this" (see CR 607.2a): the abilities that exile them and those that refer
//! to them.

use vellum_card::{Behavior, CounterKind, Effect, KeywordEffect, LentFrom, Modification, TurnStep};
use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM, Zone};
use vellum_scenario::{Permanent, run};
use vellum_scenario_types::advance_to;

/// A plain exile links nothing, so a card that later reads "exiled with this" finds no card (see
/// CR 607.2a): "The second ability refers only to cards in the exile zone that were put there as a
/// result of an instruction to exile them in the first ability."
#[test]
fn a_card_that_reads_its_exiled_cards_links_what_it_exiles() {
    let unlinked: Vec<&str> = (CARDS.cards().iter())
        .filter(|def| {
            def.faces.iter().any(|face| {
                let lends = face.abilities.iter().any(|ability| {
                    ability.layer().is_some_and(|layer| {
                        layer.modifications.iter().any(|modification| {
                            matches!(modification, Modification::Lend(lent)
                                if matches!(lent.from, LentFrom::ExiledWithThis(_)))
                        })
                    })
                });
                let targets = (face.abilities.iter())
                    .any(|ability| ability.targets().iter().any(|spec| spec.with_this));
                let does = |test: fn(&Effect) -> bool| {
                    face.abilities.iter().any(|ability| {
                        matches!(ability.body(), Behavior::Data(effect) if effect.any(&test))
                    })
                };
                // A face that also links what it exiles may exile other cards unlinked.
                (lends || targets || face.reads_exiled_with())
                    && does(|step| matches!(step, Effect::Exile(_)))
                    && !does(|step| {
                        matches!(
                            step,
                            Effect::ExileLinked(_)
                                | Effect::Keyword(KeywordEffect::LinkExiled { .. })
                        )
                    })
            })
        })
        .map(|def| def.name)
        .collect();
    assert!(unlinked.is_empty(), "use `exile_linked`: {unlinked:?}");
}

#[test]
fn mindreaver_counters_a_namesake_of_a_card_it_exiled() {
    const SCENARIO: Scenario = Scenario::new("Mindreaver counters a namesake of a card it exiled")
        .battlefield(
            P0,
            &[
                names::MINDREAVER,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(
            P0,
            &[
                names::GIANT_GROWTH,
                names::BALDUVIAN_BEARS,
                names::LLANOWAR_ELVES,
            ],
        )
        .library(
            P0,
            &[
                names::BALDUVIAN_BEARS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .actions(&[
            ME.casts(names::GIANT_GROWTH),
            ME.targets_player(ME),
            Resolve,
            Resolve,
            ME.casts(names::LLANOWAR_ELVES),
            ME.can_activate(names::MINDREAVER, false),
            Resolve,
            ME.casts(names::BALDUVIAN_BEARS),
            ME.activates(names::MINDREAVER, 1),
            Resolve,
            ME.has_cards(Zone::Graveyard, 3),
        ]);

    run(&CARDS, &SCENARIO).unwrap();
}

#[test]
fn dark_impostor_has_the_ability_of_the_creature_it_exiled() {
    const SCENARIO: Scenario =
        Scenario::new("Dark Impostor has the ability of the creature it exiled")
            .battlefield(
                P0,
                &[
                    names::DARK_IMPOSTOR,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .battlefield(P1, &[names::PRODIGAL_SORCERER])
            .actions(&[
                ME.activates(names::DARK_IMPOSTOR, 0),
                ME.targets(names::PRODIGAL_SORCERER),
                Resolve,
                ME.activates_lent(names::DARK_IMPOSTOR, 0, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
            ]);

    run(&CARDS, &SCENARIO).unwrap();
}

/// The card in exile is a new object (see CR 400.7), so "this creature" gets no counter there.
#[test]
fn dark_impostor_that_exiles_itself_gets_no_counter() {
    const SCENARIO: Scenario = Scenario::new("Dark Impostor that exiles itself gets no counter")
        .battlefield(
            P0,
            &[
                names::DARK_IMPOSTOR,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .battlefield(P1, &[names::PRODIGAL_SORCERER])
        .actions(&[
            ME.activates(names::DARK_IMPOSTOR, 0),
            ME.targets(names::DARK_IMPOSTOR),
            Resolve,
            ME.has(Zone::Exile, names::DARK_IMPOSTOR, 1),
        ]);

    run(&CARDS, &SCENARIO).unwrap();
}

#[test]
fn patchwork_crawler_has_the_ability_of_the_card_it_exiled() {
    const SCENARIO: Scenario =
        Scenario::new("Patchwork Crawler has the ability of the card it exiled")
            .battlefield(
                P0,
                &[
                    names::PATCHWORK_CRAWLER,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .graveyard(P0, &[names::PRODIGAL_SORCERER])
            .actions(&[
                ME.activates(names::PATCHWORK_CRAWLER, 0),
                Resolve,
                ME.activates_lent(names::PATCHWORK_CRAWLER, 0, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
            ]);

    run(&CARDS, &SCENARIO).unwrap();
}

#[test]
fn the_kenriths_royal_funeral_discounts_legends_for_the_card_it_exiled() {
    const SCENARIO: Scenario =
        Scenario::new("The Kenriths' Royal Funeral discounts legends for the card it exiled")
            .battlefield(
                P0,
                &[
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .hand(
                P0,
                &[
                    names::THE_KENRITHS_ROYAL_FUNERAL,
                    names::YARGLE_GLUTTON_OF_URBORG,
                ],
            )
            .graveyard(P0, &[names::YARGLE_GLUTTON_OF_URBORG])
            .library(P0, &[names::ISLAND; 5])
            .actions(&[
                ME.casts(names::THE_KENRITHS_ROYAL_FUNERAL),
                Resolve,
                ME.target_count(1),
                Resolve,
                ME.casts(names::YARGLE_GLUTTON_OF_URBORG),
                Resolve,
                ME.controls(names::YARGLE_GLUTTON_OF_URBORG, 1),
            ]);

    run(&CARDS, &SCENARIO).unwrap();
}

#[test]
fn nyla_returns_the_card_she_exiled() {
    const SCENARIO: Scenario =
        Scenario::new("Nyla returns the card she exiled once you control no Clues")
            .battlefield(P0, &[names::SWAMP; 5])
            .hand(P0, &[names::NYLA_SHIRSHU_SLEUTH])
            .graveyard(P0, &[names::ORNITHOPTER])
            .actions(&[
                ME.casts(names::NYLA_SHIRSHU_SLEUTH),
                Resolve,
                ME.target_count(1),
                Resolve,
                ME.has(Zone::Exile, names::ORNITHOPTER, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Hand, names::ORNITHOPTER, 1),
            ]);

    run(&CARDS, &SCENARIO).unwrap();
}

#[test]
fn ashiok_brings_back_a_card_that_the_last_ability_exiled() {
    const SCENARIO: Scenario =
        Scenario::new("Ashiok brings back a creature card that the last ability exiled")
            .permanents(
                P0,
                &[Permanent::new(names::ASHIOK_NIGHTMARE_WEAVER)
                    .counters(CounterKind::Loyalty, 13)],
            )
            .library(P0, &[names::ISLAND; 3])
            .library(P1, &[names::ISLAND; 3])
            .graveyard(P1, &[names::LLANOWAR_ELVES])
            .actions(&[
                ME.activates(names::ASHIOK_NIGHTMARE_WEAVER, 2),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(names::ASHIOK_NIGHTMARE_WEAVER, 1),
                ME.x(1),
                Resolve,
                ME.controls(names::LLANOWAR_ELVES, 1),
            ]);

    run(&CARDS, &SCENARIO).unwrap();
}
