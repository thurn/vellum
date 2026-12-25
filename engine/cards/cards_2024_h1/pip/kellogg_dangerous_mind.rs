// Generated from the card store by `just card header`: notes go below the end marker.
//! Kellogg, Dangerous Mind {1}{B}{R}
//! Legendary Creature — Human Mercenary, 3/2
//!
//! First strike, haste
//! Whenever Kellogg attacks, create a Treasure token.
//! Sacrifice five Treasures: Gain control of target creature for as long as you control Kellogg.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 8050f9cde02d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::KelloggDangerousMind
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[
        whenever_attacks(&create_tokens(you(), &TREASURE, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::Subtype(Subtype::Treasure),
            5,
        )]))
        .as_a_sorcery()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::WhileSource(SourceBound::YOU_CONTROL),
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
