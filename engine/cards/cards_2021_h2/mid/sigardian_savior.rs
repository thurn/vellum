// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigardian Savior {3}{W}{W}
//! Creature — Angel, 3/3
//!
//! Flying
//! When this creature enters, if you cast it, return up to two target creature cards with mana
//! value 2 or less from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread 1c2988439c45, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigardianSavior
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Cast(Objects::This))
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                mana_value_at_most(2),
            ]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
