// Generated from the card store by `just card header`: notes go below the end marker.
//! Unliving Psychopath {2}{B}{B}
//! Creature — Zombie Assassin, 0/4
//!
//! {B}: This creature gets +1/-1 until end of turn.
//! {B}, {T}: Destroy target creature with power less than this creature's power.
// End of the generated card header.
// Provisional (unread 100d1a6928ec, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnlivingPsychopath
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(Stat::Power, Comparison::LessThan, StatValue::SourcePower),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
