//! The cards exiled by an ability that a permanent has from another card, which are linked to that
//! ability and not to the permanent's own.

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{ME, P0, Resolve, Scenario};
use vellum_scenario::{Permanent, run};

const IDRIS: &str = names::IDRIS_SOUL_OF_THE_TARDIS;
/// "{1}, {T}: Draw a card, then exile a card from your hand. If cards with five or more different
/// mana values are exiled with Azor's Gateway, you gain 5 life, untap Azor's Gateway, and transform
/// it." Its mana value is 2.
const GATEWAY: &str = names::AZORS_GATEWAY;
/// "Whenever a creature enters, untap all creatures."
const ALARM: &str = names::INTRUDER_ALARM;
/// A creature that costs {0}.
const THOPTER: &str = names::ORNITHOPTER;

/// Idris exiled Azor's Gateway with her own ability and four cards with the one she borrowed from
/// it, which then sees four mana values and not five (see CR 607.5): "They can't be linked to any
/// other ability, regardless of what other abilities the object may currently have or may have had
/// in the past."
///
/// `XMage` keeps one exile zone for each permanent, and Forge's `ExiledWithSource` accepts every card
/// that the permanent exiled. Both count the Gateway and give the 5 life one card early, so this
/// lives as a native integration test rather than an oracle-checked library scenario.
#[test]
fn a_borrowed_ability_does_not_count_the_card_that_lends_it() {
    const SCENARIO: Scenario =
        Scenario::new("A borrowed ability does not count the card exiled by Idris's own ability")
            .interaction(&[
                GATEWAY,
                ALARM,
                names::PULL_FROM_ETERNITY,
                names::FERVOR,
                names::JASMINE_BOREAL,
                names::JEDIT_OJANEN,
            ])
            .permanents(P0, &[Permanent::new(IDRIS).exiled_with(&[GATEWAY])])
            .battlefield(
                P0,
                &[
                    ALARM,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .hand(
                P0,
                &[
                    THOPTER,
                    THOPTER,
                    THOPTER,
                    THOPTER,
                    names::PLAINS,
                    names::PULL_FROM_ETERNITY,
                    names::FERVOR,
                    names::JASMINE_BOREAL,
                    names::JEDIT_OJANEN,
                ],
            )
            .library(P0, &[names::ISLAND; 6])
            .actions(&[
                ME.pt(IDRIS, 5, 5),
                ME.activates_lent(IDRIS, 0, 0),
                Resolve,
                ME.picks(names::PLAINS),
                ME.casts(THOPTER),
                Resolve,
                Resolve,
                ME.activates_lent(IDRIS, 0, 0),
                Resolve,
                ME.picks(names::PULL_FROM_ETERNITY),
                ME.casts(THOPTER),
                Resolve,
                Resolve,
                ME.activates_lent(IDRIS, 0, 0),
                Resolve,
                ME.picks(names::FERVOR),
                ME.casts(THOPTER),
                Resolve,
                Resolve,
                ME.activates_lent(IDRIS, 0, 0),
                Resolve,
                ME.picks(names::JASMINE_BOREAL),
                // Mana values 0, 1, 3 and 5. The 2 of Azor's Gateway itself is not one of them.
                ME.life(20),
                ME.casts(THOPTER),
                Resolve,
                Resolve,
                ME.activates_lent(IDRIS, 0, 0),
                Resolve,
                ME.picks(names::JEDIT_OJANEN),
                ME.life(25),
                ME.tapped(IDRIS, 0),
                ME.pt(IDRIS, 5, 5),
            ]);
    if let Err(failure) = run(&CARDS, &SCENARIO) {
        panic!("{}: {failure}", SCENARIO.name);
    }
}
