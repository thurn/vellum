// Generated from the card store by `just card header`: notes go below the end marker.
//! Metalhead {4}{U}
//! Legendary Artifact Creature — Robot Turtle, 4/4
//!
//! When Metalhead enters, return up to one other target artifact or creature to its owner's hand.
//! {R}, Sacrifice another artifact: Put a +1/+1 counter on Metalhead. He gains menace and haste
//! until end of turn.
// End of the generated card header.
// Provisional (unread d113f2705628, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Metalhead
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                    ]),
                )
                .other(),
            )
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::of(
            mana("{R}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::ARTIFACT))],
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            modify(
                this(),
                &[Modification::AddKeywords(
                    Keywords::MENACE.union(Keywords::HASTE),
                )],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
