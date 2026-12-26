// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodline Necromancer {4}{B}
//! Creature — Vampire Wizard, 3/2
//!
//! Lifelink
//! When this creature enters, you may return target Vampire or Wizard creature card from your
//! graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread 0be1daa649c5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodlineNecromancer
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Whose(&Players::You),
                ]),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Wizard),
                    Filter::Whose(&Players::You),
                ]),
            ]),
        ))
        .effect(&may(you(), &return_to_battlefield(target())))])
    .card();
