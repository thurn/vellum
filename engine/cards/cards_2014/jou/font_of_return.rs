// Generated from the card store by `just card header`: notes go below the end marker.
//! Font of Return {1}{B}
//! Enchantment
//!
//! {3}{B}, Sacrifice this enchantment: Return up to three target creature cards from your graveyard
//! to your hand.
// End of the generated card header.
// Provisional (unread 86abe6f96a76, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FontOfReturn
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::up_to(
                3,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
