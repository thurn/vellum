// Generated from the card store by `just card header`: notes go below the end marker.
//! Swarm Guildmage {B}{G}
//! Creature — Elf Shaman, 2/2
//!
//! {4}{B}, {T}: Creatures you control get +1/+0 and gain menace until end of turn. (They can't be
//! blocked except by two or more creatures.)
//! {1}{G}, {T}: You gain 2 life.
// End of the generated card header.
// Phase draft e83aa0a81c45: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwarmGuildmage
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}{B}"), &[CostPart::TAP])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP])).effect(&gain_life(you(), 2)),
    ])
    .card();
