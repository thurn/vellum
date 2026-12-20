// Generated from the card store by `just card header`: notes go below the end marker.
//! Skull of Orm {3}
//! Artifact
//!
//! {5}, {T}: Return target enchantment card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 4b30cbbf1caa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
