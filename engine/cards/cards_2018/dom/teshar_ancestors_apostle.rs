// Generated from the card store by `just card header`: notes go below the end marker.
//! Teshar, Ancestor's Apostle {3}{W}
//! Legendary Creature — Bird Cleric, 2/2
//!
//! Flying
//! Whenever you cast a historic spell, return target creature card with mana value 3 or less from
//! your graveyard to the battlefield. (Artifacts, legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread 643d181e2b33, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TesharAncestorsApostle
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .card();
