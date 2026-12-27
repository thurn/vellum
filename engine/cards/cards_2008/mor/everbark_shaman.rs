// Generated from the card store by `just card header`: notes go below the end marker.
//! Everbark Shaman {4}{G}
//! Creature — Treefolk Shaman, 3/5
//!
//! {T}, Exile a Treefolk card from your graveyard: Search your library for up to two Forest cards,
//! put them onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EverbarkShaman
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::exile(1, Zone::Graveyard, Filter::Subtype(Subtype::Treefolk)),
    ]))
    .effect(&Effect::Search {
        player: Players::You,
        filter: Filter::Subtype(Subtype::Forest),
        count: Amount::Fixed(2),
        found: Found::OntoBattlefieldTapped,
    })])
    .card();
