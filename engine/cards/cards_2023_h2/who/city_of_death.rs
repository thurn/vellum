// Generated from the card store by `just card header`: notes go below the end marker.
//! City of Death {2}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after VI.)
//! I — Create a Treasure token.
//! II, III, IV, V, VI — Create a token that's a copy of target non-Saga token you control.
// End of the generated card header.
// Provisional (unread cb6df041785b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::CityOfDeath
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::chapters::<2, 6>()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Subtype(Subtype::Saga)),
                    Filter::Whose(&Players::You),
                    Filter::Token,
                ]),
            ))
            .effect(&create_copy(you(), target())),
    ])
    .card()
    .creating(&[&TREASURE]);
