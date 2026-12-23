// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhino's Rampage {R/G}
//! Sorcery
//!
//! Target creature you control gets +1/+0 until end of turn. It fights target creature an opponent
//! controls. When excess damage is dealt to the creature an opponent controls this way, destroy up
//! to one target noncreature artifact with mana value 3 or less.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhinosRampage
    .abilities(&[
        Ability::spell()
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                ])),
            ])
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ),
                fight(target(), nth_target(1)),
                reflexive(
                    Condition::Compare(
                        Amount::ExcessDamage(nth_target(1)),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    1,
                ),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&creature()),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
