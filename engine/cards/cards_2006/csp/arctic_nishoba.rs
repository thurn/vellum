// Generated from the card store by `just card header`: notes go below the end marker.
//! Arctic Nishoba {5}{G}
//! Creature — Cat Warrior, 6/6
//!
//! Trample
//! Cumulative upkeep {G} or {W} (At the beginning of your upkeep, put an age counter on this
//! permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! When this creature dies, you gain 2 life for each age counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcticNishoba
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{G/W}"))),
        Ability::triggered(&Trigger::DIES).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Times(2, &Amount::Counters(Objects::This, CounterKind::Age)),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NISHOBA: &str = Card::ArcticNishoba;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("each age counter is paid with either color")
            .at(2, P1, TurnStep::End)
            .permanents(P0, &[Permanent::new(NISHOBA).counters(CounterKind::Age, 1)])
            .battlefield(P0, &[Card::Forest, Card::Plains])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.controls(NISHOBA, 1),
                ME.counters(NISHOBA, CounterKind::Age, 2),
                ME.tapped(Card::Forest, 1),
                ME.tapped(Card::Plains, 1),
            ]),
        Scenario::new("unpaid, it dies with the counter just put on it")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[NISHOBA, Card::Forest])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.no(),
                ME.has(Zone::Graveyard, NISHOBA, 1),
                Resolve,
                ME.life(22),
            ]),
    ];
}
