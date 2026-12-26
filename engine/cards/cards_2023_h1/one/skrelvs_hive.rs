// Generated from the card store by `just card header`: notes go below the end marker.
//! Skrelv's Hive {1}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, you lose 1 life and create a 1/1 colorless Phyrexian Mite
//! artifact creature token with toxic 1 and "This token can't block."
//! Corrupted — As long as an opponent has three or more poison counters, creatures you control with
//! toxic have lifelink.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Skrelv's Hive
static PHYREXIAN_MITE: CardDef = Token::PhyrexianMiteToken
    .abilities(&[
        Ability::toxic(1),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
    ])
    .card();

/// "An opponent has three or more poison counters."
const CORRUPTED: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::PlayerCounters(Players::You, CounterKind::Poison),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::SkrelvsHive
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            lose_life(you(), 1),
            create_tokens(you(), &PHYREXIAN_MITE, 1),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), yours(), Filter::WithToxic])),
            condition: Some(CORRUPTED),
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        })
        .corrupted(),
    ])
    .wordings(&[Wording::of(0).says_you_at(&[0]).joined(&[Join::And])])
    .card()
    .creating(&[&PHYREXIAN_MITE]);
