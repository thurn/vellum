// Generated from the card store by `just card header`: notes go below the end marker.
//! Restoration Specialist {1}{W}
//! Creature — Dwarf Artificer, 2/1
//!
//! {W}, Sacrifice this creature: Return up to one target artifact card and up to one target
//! enchantment card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 1b2498041cbb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestorationSpecialist
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE]))
            .targeting(&[
                TargetSpec::up_to_one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::up_to_one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::You),
                    ]),
                ),
            ])
            .effect(&return_to_hand(Objects::And(&target(), &nth_target(1)))),
    ])
    .card();
