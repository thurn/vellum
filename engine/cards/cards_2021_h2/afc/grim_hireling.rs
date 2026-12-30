// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Hireling {3}{B}
//! Creature — Tiefling Rogue, 3/2
//!
//! Whenever one or more creatures you control deal combat damage to a player, create two Treasure
//! tokens.
//! {B}, Sacrifice X Treasures: Target creature gets -X/-X until end of turn. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::GrimHireling
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &TREASURE, 2)),
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::sacrifice_x(Filter::Subtype(Subtype::Treasure))],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
