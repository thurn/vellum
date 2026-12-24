// Generated from the card store by `just card header`: notes go below the end marker.
//! Skull of Orm {3}
//! Artifact
//!
//! {5}, {T}: Return target enchantment card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 4b30cbbf1caa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkullOfOrm
    .abilities(
        &[Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target()))],
    )
    .card();
