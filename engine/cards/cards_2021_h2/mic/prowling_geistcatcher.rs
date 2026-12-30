// Generated from the card store by `just card header`: notes go below the end marker.
//! Prowling Geistcatcher {3}{B}
//! Creature — Human Rogue, 2/4
//!
//! Whenever you sacrifice another creature, exile it. If that creature was a token, put a +1/+1
//! counter on this creature.
//! When this creature leaves the battlefield, return each card exiled with it to the battlefield
//! under your control.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::ProwlingGeistcatcher
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&sequence(&[
            exile_linked(that_card()),
            if_then(
                Condition::Is(Objects::TriggeredOn, Filter::Token),
                &add_counters(this(), CounterKind::PlusOne, 1),
            ),
        ])),
        Ability::triggered(&Trigger::LEAVES).effect(&put_onto_battlefield(&PutOnto {
            objects: exiled_with_this(),
            under: Some(you()),
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .wordings(&[
        Wording::of(0).refers(&[
            (0, Reference::It),
            (1, Reference::That(ReferenceNoun::Creature)),
        ]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
