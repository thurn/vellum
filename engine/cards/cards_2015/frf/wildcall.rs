// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildcall {X}{G}{G}
//! Sorcery
//!
//! Manifest the top card of your library, then put X +1/+1 counters on it. (To manifest a card, put
//! it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost
//! if it's a creature card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wildcall
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::manifest_top(&Players::You, 1),
        Effect::AddCounters {
            objects: those(),
            kind: CounterKind::PlusOne,
            count: Amount::X,
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("With X zero, the manifested card gets no counters")
                .hand(P0, &[Card::Wildcall])
                .battlefield(P0, &[Card::Forest, Card::Forest])
                .library(P0, &[Prop::GreenCreature])
                .actions(&[
                    ME.casts(Card::Wildcall),
                    Resolve,
                    ME.face_down(Prop::GreenCreature, 1),
                    ME.pt(Prop::GreenCreature, 2, 2),
                ]),
        ];
}
