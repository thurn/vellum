// Generated from the card store by `just card header`: notes go below the end marker.
//! Ironclad Slayer {2}{W}
//! Creature — Human Warrior, 3/2
//!
//! When this creature enters, you may return target Aura or Equipment card from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (unread 032c43729a2d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IroncladSlayer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Subtype(Subtype::Aura), Filter::Whose(&Players::You)]),
                Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::Whose(&Players::You),
                ]),
            ]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
