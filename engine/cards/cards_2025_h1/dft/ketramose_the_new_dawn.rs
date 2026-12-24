// Generated from the card store by `just card header`: notes go below the end marker.
//! Ketramose, the New Dawn {1}{W}{B}
//! Legendary Creature — God, 4/4
//!
//! Menace, lifelink, indestructible
//! Ketramose can't attack or block unless there are seven or more cards in exile.
//! Whenever one or more cards are put into exile from graveyards and/or the battlefield during your
//! turn, you draw a card and lose 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KetramoseTheNewDawn
    .keywords(
        Keywords::MENACE
            .union(Keywords::LIFELINK)
            .union(Keywords::INDESTRUCTIBLE),
    )
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Exile,
                filter: Filter::Any,
            }),
            Comparison::AtLeast,
            Amount::Fixed(7),
        ))),
        Ability::triggered(&Trigger::put_into_exile(
            ZoneSet::GRAVEYARD.union(ZoneSet::BATTLEFIELD),
            Filter::Any,
        ))
        .triggers_while(&Condition::TurnOf(Players::You))
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .card();
