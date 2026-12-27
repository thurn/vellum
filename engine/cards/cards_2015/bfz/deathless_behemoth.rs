// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathless Behemoth {6}
//! Creature — Eldrazi, 6/6
//!
//! Vigilance
//! Sacrifice two Eldrazi Scions: Return this card from your graveyard to your hand. Activate only
//! as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathlessBehemoth
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
        Filter::All(&[
            Filter::Subtype(Subtype::Scion),
            Filter::Subtype(Subtype::Eldrazi),
        ]),
        2,
    )]))
    .as_a_sorcery()
    .in_graveyard()
    .effect(&return_to_hand(this()))])
    .card();
