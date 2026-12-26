// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonebinder's Familiar {W}
//! Creature — Spirit Dog, 1/1
//!
//! Whenever one or more cards are put into exile during your turn, put a +1/+1 counter on this
//! creature. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StonebindersFamiliar
    .abilities(&[
        Ability::triggered(&Trigger::put_into_exile_from_anywhere(Filter::Any))
            .triggers_while(&Condition::TurnOf(Players::You))
            .triggers_once_each_turn()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FAMILIAR: &str = Card::StonebindersFamiliar;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A card exiled from a hand puts a counter on it")
            .interaction(&[Card::ForceOfWill])
            .battlefield(P0, &[FAMILIAR, Card::Island, Card::Island, Card::Island])
            .hand(
                P0,
                &[Prop::UntargetedSpell, Card::ForceOfWill, Prop::Instant],
            )
            .actions(&[
                ME.casts(Prop::UntargetedSpell),
                Action::Cast {
                    player: P0,
                    card: Card::ForceOfWill,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.has(Zone::Exile, Prop::Instant, 1),
                Resolve,
                ME.pt(FAMILIAR, 2, 2),
            ]),
        Scenario::new("A spell cast with flashback is exiled from the stack")
            .interaction(&[Card::ThinkTwice])
            .battlefield(P0, &[FAMILIAR, Card::Island, Card::Island, Card::Island])
            .graveyard(P0, &[Card::ThinkTwice])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: Card::ThinkTwice,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.pt(FAMILIAR, 1, 1),
                Resolve,
                ME.has(Zone::Exile, Card::ThinkTwice, 1),
                Resolve,
                ME.pt(FAMILIAR, 2, 2),
            ]),
    ];
}
