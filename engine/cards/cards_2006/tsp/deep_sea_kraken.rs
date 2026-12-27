// Generated from the card store by `just card header`: notes go below the end marker.
//! Deep-Sea Kraken {7}{U}{U}{U}
//! Creature — Kraken, 6/6
//!
//! This creature can't be blocked.
//! Suspend 9—{2}{U} (Rather than cast this card from your hand, you may pay {2}{U} and exile it
//! with nine time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost. It has haste.)
//! Whenever an opponent casts a spell, if this card is suspended, remove a time counter from it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Suspend's "if this card is suspended".
static SUSPENDED: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::Time),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::DeepSeaKraken
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::suspend(9, mana("{2}{U}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::triggered(&const { Trigger::casts(Players::EachOpponent, Filter::Any) })
            .in_zones(ZoneSet::EXILE)
            .only_if(&SUSPENDED)
            .effect(&remove_counters(this(), CounterKind::Time, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::DeepSeaKraken;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An opponent's spell changes the suspended card's time counters")
                .hand(P0, &[SELF])
                .battlefield(P0, &[Card::Island; 3])
                .hand(P1, &[Prop::GreenCreature])
                .battlefield(P1, &[Card::Forest, Card::Forest])
                .library(P1, &[Card::Island; 3])
                .actions(&[
                    ME.activates(SELF, 1),
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(Prop::GreenCreature),
                    Resolve,
                    // The trigger resolved first: the spell has not.
                    THEM.controls(Prop::GreenCreature, 0),
                    ME.has(Zone::Exile, SELF, 1),
                ]),
        ];
}
