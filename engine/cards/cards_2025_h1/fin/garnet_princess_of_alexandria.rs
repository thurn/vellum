// Generated from the card store by `just card header`: notes go below the end marker.
//! Garnet, Princess of Alexandria {G}{W}
//! Legendary Creature — Human Noble Cleric, 2/2
//!
//! Lifelink
//! Whenever Garnet attacks, you may remove a lore counter from each of any number of Sagas you
//! control. Put a +1/+1 counter on Garnet for each lore counter removed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Any number of Sagas you control": one with no lore counter gives none.
static YOUR_SAGAS: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Saga),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::GarnetPrincessOfAlexandria
    .keywords(Keywords::LIFELINK)
    .abilities(&[whenever_attacks(&sequence(&[
        choose_any_number(
            you(),
            YOUR_SAGAS,
            Prompt::remove_counter_each(CounterKind::Lore),
        ),
        remove_counters(those(), CounterKind::Lore, 1),
        Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::ThatMany,
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Garnet removes a lore counter from Summon: Choco/Mog as she attacks")
                .interaction(&[Card::SummonChocoMog])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::GarnetPrincessOfAlexandria,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P0, &[Card::SummonChocoMog])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::SummonChocoMog),
                    Action::choose(P0, DecisionKind::Attacker, Card::GarnetPrincessOfAlexandria),
                    Action::choose(P0, DecisionKind::ChooseUpTo, Card::SummonChocoMog),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::SummonChocoMog,
                        kind: CounterKind::Lore,
                        count: 0,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 16,
                    }),
                ]),
        ];
}
