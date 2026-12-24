// Generated from the card store by `just card header`: notes go below the end marker.
//! Luke Cage, Power Man {3}{W}
//! Legendary Creature — Human Hero, 2/5
//!
//! Unbreakable Skin — Whenever Luke Cage attacks alone, he gets +2/+0 and gains indestructible
//! until end of turn. (Damage and effects that say "destroy" don't destroy him.)
// End of the generated card header.
// Phase draft d57076b911ac: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LukeCagePowerMan
    .abilities(&[Ability::triggered(
        &const { Trigger::attacks_alone(vellum_card::Subject::This, Players::You) },
    )
    .effect(&modify(
        this(),
        &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
        ],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Unbreakable Skin")])
    .card();
