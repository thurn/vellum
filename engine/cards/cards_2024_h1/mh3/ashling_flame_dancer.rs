// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashling, Flame Dancer {2}{R}{R}
//! Legendary Creature — Elemental Shaman, 4/4
//!
//! You don't lose unspent red mana as steps and phases end.
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, discard a card, then draw a
//! card. If this is the second time this ability has resolved this turn, Ashling deals 2 damage to
//! each opponent and each creature they control. If it's the third time, add {R}{R}{R}{R}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_CREATURES: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Whose(&Players::EachOpponent),
]));

pub static CARD: CardDef = Printed::AshlingFlameDancer
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::keeps_unspent_mana(ManaColor::Red)),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::casts_or_copies(
            Players::You,
            instant_or_sorcery(),
        ))
        .effect(&sequence(&[
            discard(you(), 1),
            draw(you(), 1),
            if_then(
                Condition::Compare(
                    Amount::TimesResolvedThisTurn,
                    Comparison::Equal,
                    Amount::Fixed(2),
                ),
                &Effect::DealDamage {
                    to: Recipients::Both(Players::EachOpponent, THEIR_CREATURES),
                    amount: Amount::Fixed(2),
                },
            ),
            if_then(
                Condition::Compare(
                    Amount::TimesResolvedThisTurn,
                    Comparison::Equal,
                    Amount::Fixed(3),
                ),
                &add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(4)),
            ),
        ]))
        .magecraft(),
    ])
    .card();
