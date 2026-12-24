// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Reclamation {B}
//! Enchantment
//!
//! {1}{B}, Pay 2 life: Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 1bae599ee666, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianReclamation
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::Life(2)]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
