// Generated from the card store by `just card header`: notes go below the end marker.
//! Odunos River Trawler {2}{B}
//! Creature — Zombie, 2/2
//!
//! When this creature enters, return target enchantment creature card from your graveyard to your
//! hand.
//! {W}, Sacrifice this creature: Return target enchantment creature card from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (unread 4189d22e1cff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OdunosRiverTrawler
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
