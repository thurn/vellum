// Generated from the card store by `just card header`: notes go below the end marker.
//! Glava, Five-Advents Mage {5}{G}{G}
//! Legendary Creature — Human Wizard, 5/5
//!
//! Whenever you cast a permanent spell with {X} in its mana cost or activate an ability with {X} in
//! its activation cost that isn't a mana ability, you may have the value of X become 5. Do this
//! only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ACTIVATES: Trigger = Trigger::activates(Players::You);

pub static CARD: CardDef = Printed::GlavaFiveAdventsMage
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(Players::You, Filter::Types(Types::PERMANENT)).also(&ACTIVATES) },
    )
    .only_if(&Condition::ActivationCostHasX)
    .do_only_once_each_turn()
    .effect(&may(Players::You, &set_x(Objects::TriggeredOn, 5)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GLAVA: &str = Card::GlavaFiveAdventsMage;
    const ENDLESS: &str = Card::EndlessOne;
    const PINNACLE: &str = Card::HelixPinnacle;
    const BLAZE: &str = Card::Blaze;
    const ROCKETS: &str = Card::WizardsRockets;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Casting an X permanent spell sets X to 5 once each turn")
            .interaction(&[ENDLESS])
            .battlefield(P0, &[GLAVA, MOUNTAIN])
            .hand(P0, &[ENDLESS, ENDLESS])
            .actions(&[
                ME.casts(ENDLESS),
                ME.x(0),
                Resolve,
                ME.yes(),
                Resolve,
                ME.counters(ENDLESS, CounterKind::PlusOne, 5),
                ME.casts(ENDLESS),
                ME.x(0),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, ENDLESS, 1),
            ]),
        Scenario::new("Declining the first trigger lets you set X to 5 on the second")
            .interaction(&[ENDLESS])
            .battlefield(P0, &[GLAVA, MOUNTAIN])
            .hand(P0, &[ENDLESS, ENDLESS])
            .actions(&[
                ME.casts(ENDLESS),
                ME.x(0),
                Resolve,
                ME.no(),
                Resolve,
                ME.has(Zone::Graveyard, ENDLESS, 1),
                ME.casts(ENDLESS),
                ME.x(0),
                Resolve,
                ME.yes(),
                Resolve,
                ME.counters(ENDLESS, CounterKind::PlusOne, 5),
            ]),
        Scenario::new("Activating a non-mana X ability sets X to 5")
            .interaction(&[PINNACLE])
            .battlefield(P0, &[GLAVA, PINNACLE, MOUNTAIN])
            .actions(&[
                ME.activates(PINNACLE, 0),
                ME.x(0),
                Resolve,
                ME.yes(),
                Resolve,
                ME.counters(PINNACLE, CounterKind::Tower, 5),
            ]),
        Scenario::new("Sorcery with X does not trigger Glava")
            .interaction(&[BLAZE])
            .battlefield(P0, &[GLAVA, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[BLAZE])
            .actions(&[
                ME.casts(BLAZE),
                ME.x(1),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                THEM.life(19),
            ]),
        Scenario::new("Mana ability with X does not trigger Glava")
            .interaction(&[ROCKETS, ENDLESS])
            .battlefield(P0, &[GLAVA, ROCKETS, MOUNTAIN])
            .hand(P0, &[ENDLESS])
            .library(P0, &[MOUNTAIN])
            .actions(&[
                ME.activates(ROCKETS, 1),
                ME.x(0),
                // Only Wizard's Rockets's dies trigger is on the stack, not Glava.
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, ROCKETS, 1),
                ME.casts(ENDLESS),
                ME.x(0),
                Resolve,
                ME.yes(),
                Resolve,
                ME.counters(ENDLESS, CounterKind::PlusOne, 5),
            ]),
    ];
}
