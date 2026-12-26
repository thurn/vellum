// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazoret the Fervent {3}{R}
//! Legendary Creature — God, 5/4
//!
//! Indestructible, haste
//! Hazoret can't attack or block unless you have one or fewer cards in hand.
//! {2}{R}, Discard a card: Hazoret deals 2 damage to each opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::HazoretTheFervent
    .keywords(Keywords::HASTE.union(Keywords::INDESTRUCTIBLE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
            Comparison::AtMost,
            Amount::Fixed(1),
        ))),
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::discard(Filter::Any)])).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            },
        ),
    ])
    .card();
