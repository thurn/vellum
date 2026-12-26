// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreamwinder {3}{U}
//! Creature — Serpent, 4/3
//!
//! This creature can't attack unless defending player controls an Island.
//! {U}, Sacrifice an Island: Target land becomes an Island until end of turn.
// End of the generated card header.
// Provisional (unread b70b8d475c4a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dreamwinder
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&permanents_controlled_by(
                &Players::DefendingPlayer,
                Filter::Subtype(Subtype::Island),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))),
        Ability::activated(Cost::of(
            mana("{U}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Island))],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&modify(
            target(),
            &[Modification::SetLandTypes(BasicLandTypes::ISLAND)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
