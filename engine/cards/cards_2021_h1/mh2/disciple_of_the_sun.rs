// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of the Sun {4}{W}
//! Creature — Human Cleric, 3/3
//!
//! Lifelink
//! When this creature enters, return target permanent card with mana value 3 or less from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread 0bbbb64085d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscipleOfTheSun
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
                mana_value_at_most(3),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
