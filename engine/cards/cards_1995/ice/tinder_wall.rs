// Generated from the card store by `just card header`: notes go below the end marker.
//! Tinder Wall {G}
//! Creature — Plant Wall, 0/3
//!
//! Defender (This creature can't attack.)
//! Sacrifice this creature: Add {R}{R}.
//! {R}, Sacrifice this creature: It deals 2 damage to target creature it's blocking.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TinderWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::mana(
            Cost::of_parts(&[CostPart::SACRIFICE]),
            ManaSet::of(ManaColor::Red, 2),
        ),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::BlockedBy, &this()),
            ])))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
