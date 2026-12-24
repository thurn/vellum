// Generated from the card store by `just card header`: notes go below the end marker.
//! Minotaur Illusionist {3}{U}{R}
//! Creature — Minotaur Wizard, 3/4
//!
//! {1}{U}: This creature gains shroud until end of turn. (It can't be the target of spells or
//! abilities.)
//! {R}, Sacrifice this creature: It deals damage equal to its power to target creature.
// End of the generated card header.
// Phase draft 186f42489957: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinotaurIllusionist
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .card();
