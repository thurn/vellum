// Generated from the card store by `just card header`: notes go below the end marker.
//! Ronom Hulk {4}{G}
//! Creature — Beast, 5/6
//!
//! Protection from snow
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Provisional (unread c1699eac543f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RonomHulk
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &Filter::Supertypes(Supertypes::SNOW),
            ))],
        }),
    ])
    .card();
