// Generated from the card store by `just card header`: notes go below the end marker.
//! Spelleater Wolverine {2}{R}
//! Creature — Wolverine, 3/2
//!
//! This creature has double strike as long as there are three or more instant and/or sorcery cards
//! in your graveyard.
// End of the generated card header.
// Provisional (unread c4c88ad375e9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpelleaterWolverine
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            )),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
