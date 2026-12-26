// Generated from the card store by `just card header`: notes go below the end marker.
//! Struggle for Skemfar {3}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature you control. Then that creature fights up to one target
//! creature you don't control. (Each deals damage equal to its power to the other.)
//! Foretell {G} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StruggleForSkemfar
    .abilities(&[
        Ability::spell()
            .targeting(&[
                TargetSpec::one(TargetKind::Permanent, creature_you_control()),
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                ),
            ])
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                fight(target(), nth_target(1)),
            ])),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{G}"))])
    .card();
