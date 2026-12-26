// Generated from the card store by `just card header`: notes go below the end marker.
//! Bontu the Glorified {2}{B}
//! Legendary Creature — God, 4/6
//!
//! Menace, indestructible
//! Bontu can't attack or block unless a creature died under your control this turn.
//! {1}{B}, Sacrifice another creature: Scry 1. Each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::BontuTheGlorified
    .keywords(Keywords::INDESTRUCTIBLE.union(Keywords::MENACE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Tally(
                Players::You,
                Tally::ZoneMoves(ZoneMoves::died(&Filter::Types(Types::CREATURE))),
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .effect(&sequence(&[
            scry(you(), 1),
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop, Join::And])])
    .card();
