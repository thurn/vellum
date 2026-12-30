// Generated from the card store by `just card header`: notes go below the end marker.
//! Don Andres, the Renegade {1}{U}{B}{R}
//! Legendary Creature — Vampire Pirate, 4/3
//!
//! Each creature you control but don't own gets +2/+2, has menace and deathtouch, and is a Pirate
//! in addition to its other types.
//! Whenever you cast a noncreature spell you don't own, create two tapped Treasure tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const NOT_YOURS: Filter = Filter::Not(&Filter::Owned(&Players::You));

pub static CARD: CardDef = Printed::DonAndresTheRenegade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                NOT_YOURS,
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::MENACE.union(Keywords::DEATHTOUCH)),
                Modification::AddSubtype(Subtype::Pirate),
            ],
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::All(&[noncreature(), NOT_YOURS]),
        ))
        .effect(&create_tapped_tokens(you(), &TREASURE, 2)),
    ])
    .card()
    .creating(&[&TREASURE]);
