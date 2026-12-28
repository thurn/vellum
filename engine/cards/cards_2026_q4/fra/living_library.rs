// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Library {2}
//! Artifact Creature — Book Illusion, 0/4
//!
//! {6}, Sacrifice this creature: Choose target creature or planeswalker an opponent controls. Its
//! owner shuffles it into their library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingLibrary
    .abilities(&[
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ]),
            ))
            .effect(&shuffle_into(owner_of(target()), target())),
    ])
    .wordings(&[Wording::of(0).says_owner_shuffles()])
    .card();
