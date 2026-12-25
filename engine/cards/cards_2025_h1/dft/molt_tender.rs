// Generated from the card store by `just card header`: notes go below the end marker.
//! Molt Tender {G}
//! Creature — Insect Druid, 1/1
//!
//! {T}: Mill a card. (Put the top card of your library into your graveyard.)
//! {T}, Exile a card from your graveyard: Add one mana of any color.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltTender
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&mill(you(), 1)),
        Ability::mana(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::exile(1, Zone::Graveyard, Filter::Any),
            ]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
