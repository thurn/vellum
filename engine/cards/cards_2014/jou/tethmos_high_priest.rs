// Generated from the card store by `just card header`: notes go below the end marker.
//! Tethmos High Priest {2}{W}
//! Creature — Cat Cleric, 2/3
//!
//! Heroic — Whenever you cast a spell that targets this creature, return target creature card with
//! mana value 2 or less from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread d18db837d669, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TethmosHighPriest
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(2),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .card();
