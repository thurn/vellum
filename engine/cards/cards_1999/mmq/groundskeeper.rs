// Generated from the card store by `just card header`: notes go below the end marker.
//! Groundskeeper {G}
//! Creature — Human Druid, 1/1
//!
//! {1}{G}: Return target basic land card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 36ad9524c3a2, rulings, ui): `just set debt` says what is left to settle.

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
