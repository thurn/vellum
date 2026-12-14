// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Warhawk {4}{W}
//! Creature — Bird Soldier, 2/2
//!
//! Amplify 1 (As this creature enters, put a +1/+1 counter on it for each Bird and/or Soldier card
//! you reveal in your hand.)
//! Flying
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenWarhawk
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::amplify(1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WARHAWK: &str = Card::AvenWarhawk;
    const SOLDIER: &str = Card::EliteVanguard;
    const PLAINS: &[&str] = &[Card::Plains; 5];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Aven Warhawk reveals two Soldier cards and enters as a 4/4")
            .interaction(&[SOLDIER])
            .hand(P0, &[WARHAWK, SOLDIER, SOLDIER])
            .battlefield(P0, PLAINS)
            .actions(&[
                ME.casts(WARHAWK),
                Resolve,
                ME.picks_up_to(SOLDIER),
                ME.picks_up_to(SOLDIER),
                ME.counters(WARHAWK, CounterKind::PlusOne, 2),
                ME.pt(WARHAWK, 4, 4),
            ]),
        Scenario::new("Aven Warhawk reveals nothing and enters as a 2/2")
            .interaction(&[SOLDIER])
            .hand(P0, &[WARHAWK, SOLDIER])
            .battlefield(P0, PLAINS)
            .actions(&[
                ME.casts(WARHAWK),
                Resolve,
                ME.done_picking(),
                ME.counters(WARHAWK, CounterKind::PlusOne, 0),
                ME.pt(WARHAWK, 2, 2),
            ]),
        // An Elk shares no creature type with a Bird Soldier, so once the Soldier is revealed
        // nothing is left to reveal and the Warhawk enters.
        Scenario::new("Aven Warhawk can't reveal a card that shares no creature type with it")
            .interaction(&[SOLDIER])
            .hand(P0, &[WARHAWK, SOLDIER, Prop::Vanilla])
            .battlefield(P0, PLAINS)
            .actions(&[
                ME.casts(WARHAWK),
                Resolve,
                ME.picks_up_to(SOLDIER),
                ME.counters(WARHAWK, CounterKind::PlusOne, 1),
                ME.pt(WARHAWK, 3, 3),
            ]),
    ];
}
