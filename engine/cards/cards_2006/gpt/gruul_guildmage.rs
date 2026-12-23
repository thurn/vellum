// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruul Guildmage {R/G}{R/G}
//! Creature — Human Shaman, 2/2
//!
//! ({R/G} can be paid with either {R} or {G}.)
//! {3}{R}, Sacrifice a land: This creature deals 2 damage to target player or planeswalker.
//! {3}{G}: Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 65405833517f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruulGuildmage
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{3}{R}"),
            &[CostPart::sacrifice(Filter::Types(Types::LAND))],
        ))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(2)),
        Ability::activated(Cost::mana(mana("{3}{G}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
