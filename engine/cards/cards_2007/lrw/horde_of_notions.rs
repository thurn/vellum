// Generated from the card store by `just card header`: notes go below the end marker.
//! Horde of Notions {W}{U}{B}{R}{G}
//! Legendary Creature — Elemental, 5/5
//!
//! Vigilance, trample, haste
//! {W}{U}{B}{R}{G}: You may play target Elemental card from your graveyard without paying its mana
//! cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HordeOfNotions
    .keywords(
        Keywords::HASTE
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[Ability::activated(Cost::mana(mana("{W}{U}{B}{R}{G}")))
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Subtype(Subtype::Elemental),
            Filter::Whose(&Players::You),
        ])))
        .effect(&may_play_free(you(), target()))])
    .card();
