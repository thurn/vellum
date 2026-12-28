// Generated from the card store by `just card header`: notes go below the end marker.
//! Exploratory Mission {2}{R}{R}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, put a quest counter on this enchantment. Then
//! exile cards from the top of your library until you exile a nonland card. You may play that card
//! this turn. If this enchantment has five or more quest counters on it, add {R}{R}.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExploratoryMission
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .landfall()
    .effect(&sequence(&[
        add_counters(this(), CounterKind::Quest, 1),
        Effect::ExileUntil {
            player: Players::You,
            matching: ExileMatch::Card {
                filter: nonland(),
                below: None,
            },
            when_found: &permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        },
        if_then(
            Condition::Compare(
                Amount::Counters(this(), CounterKind::Quest),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ),
            &add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(2)),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Exploratory Mission's fifth quest counter adds two red mana")
                .permanents(
                    P0,
                    &[Permanent::new(Card::ExploratoryMission).counters(CounterKind::Quest, 4)],
                )
                .hand(P0, &[Card::Mountain])
                .library(P0, &[Card::Island, Prop::Vanilla])
                .actions(&[
                    ME.plays(Card::Mountain),
                    Resolve,
                    ME.counters(Card::ExploratoryMission, CounterKind::Quest, 5),
                    ME.has(Zone::Exile, Card::Island, 1),
                    ME.has(Zone::Exile, Prop::Vanilla, 1),
                    ME.mana(ManaColor::Red, 2),
                ]),
        ];
}
