// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Lightning {3}{R}
//! Creature — Elemental Shaman, 3/2
//!
//! When this creature dies, return target instant or sorcery card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 4e1156f85940, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingLightning
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
