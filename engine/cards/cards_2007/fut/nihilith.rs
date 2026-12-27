// Generated from the card store by `just card header`: notes go below the end marker.
//! Nihilith {4}{B}{B}
//! Creature — Horror, 4/4
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! Suspend 7—{1}{B} (Rather than cast this card from your hand, you may pay {1}{B} and exile it
//! with seven time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost. It has haste.)
//! Whenever a card is put into an opponent's graveyard from anywhere, if this card is suspended,
//! you may remove a time counter from this card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nihilith
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::suspend(7, mana("{1}{B}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                    vellum_card::Subject::A(Filter::Any),
                )
                .whose(Players::EachOpponent)
            },
        )
        .in_zones(ZoneSet::EXILE)
        .only_if(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::Time),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&may(you(), &remove_counters(this(), CounterKind::Time, 1))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
