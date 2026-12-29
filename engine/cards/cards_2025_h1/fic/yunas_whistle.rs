// Generated from the card store by `just card header`: notes go below the end marker.
//! Yuna's Whistle {1}{G}{G}
//! Instant
//!
//! Reveal cards from the top of your library until you reveal a creature card. Put that card into
//! your hand and the rest on the bottom of your library in a random order. When you reveal a
//! creature card this way, put X +1/+1 counters on target creature you control, where X is the mana
//! value of that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YunasWhistle
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            reveal_until_then(
                you(),
                Filter::Types(Types::CREATURE),
                &Revealed {
                    found: PutTo::Hand { reveal: false },
                    rest: LibraryRest::Bottom(LibraryOrder::Random),
                    matches: 1,
                },
            ),
            reflexive_carrying(
                Condition::Is(Objects::LastOfThose, Filter::Any),
                1,
                &Amount::ManaValue(Objects::LastOfThose),
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
