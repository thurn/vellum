// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimensional Breach {5}{W}{W}
//! Sorcery
//!
//! Exile all permanents. For as long as any of those cards remain exiled, at the beginning of each
//! player's upkeep, that player returns one of the exiled cards they own to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EACH_UPKEEP: Trigger =
    Trigger::step(TurnStep::Upkeep, Players::EachPlayer).until(Duration::WhileAnyCarriedExiled);

pub static CARD: CardDef = Printed::DimensionalBreach
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            exile(permanents(Filter::Any)),
            delay_with(1, those()),
        ])),
        Ability::triggered(&EACH_UPKEEP).effect(&Effect::OwnersPut(&Effect::Choice(
            ChoiceEffect::ReturnOneOf {
                player: Players::ThatPlayer,
                among: Objects::Carried,
            },
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BREACH: &str = Card::DimensionalBreach;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Each player returns one exiled card they own at each of their upkeeps")
                .battlefield(P0, &[Card::Plains; 7])
                .battlefield(P1, &[Prop::Vanilla])
                .hand(P0, &[BREACH])
                .library(P0, &[Card::Island; 3])
                .library(P1, &[Card::Island; 3])
                .actions(&[
                    ME.casts(BREACH),
                    Resolve,
                    ME.has(Zone::Exile, Card::Plains, 7),
                    THEM.has(Zone::Exile, Prop::Vanilla, 1),
                    advance_to(2, TurnStep::Upkeep),
                    Resolve,
                    THEM.controls(Prop::Vanilla, 1),
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    ME.picks(Card::Plains),
                    ME.controls(Card::Plains, 1),
                    ME.has(Zone::Exile, Card::Plains, 6),
                ]),
        ];
}
