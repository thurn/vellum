// Generated from the card store by `just card header`: notes go below the end marker.
//! Icefall {2}{R}{R}
//! Sorcery
//!
//! Destroy target artifact or land.
//! Recover {R}{R} (When a creature is put into your graveyard from the battlefield, you may pay
//! {R}{R}. If you do, return this card from your graveyard to your hand. Otherwise, exile this
//! card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Icefall
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
            ))
            .effect(&destroy(target())),
        Ability::recover(Cost::mana(mana("{R}{R}"))),
    ])
    .card();
