// Generated from the card store by `just card header`: notes go below the end marker.
//! Groundskeeper {G}
//! Creature — Human Druid, 1/1
//!
//! {1}{G}: Return target basic land card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 36ad9524c3a2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Groundskeeper
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}")))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
