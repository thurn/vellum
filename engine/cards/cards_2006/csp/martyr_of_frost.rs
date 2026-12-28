// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyr of Frost {U}
//! Creature — Human Wizard, 1/1
//!
//! {2}, Reveal X blue cards from your hand, Sacrifice this creature: Counter target spell unless
//! its controller pays {X}.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MartyrOfFrost
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[
            CostPart::reveal_x(Filter::Colors(Colors::BLUE)),
            CostPart::SACRIFICE,
        ],
    ))
    .target(&TargetSpec::spell())
    .effect(&unless_its_controller_pays(&counter(target()), mana("{X}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FROST: &str = Card::MartyrOfFrost;
    const ELK: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Martyr of Frost counters a spell whose controller can't pay X")
            .battlefield(P0, &[FROST, Card::Island, Card::Island])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[FROST, ELK])
            .hand(P1, &[ELK])
            .actions(&[
                THEM.casts(ELK),
                ME.activates(FROST, 0),
                ME.x(2),
                ME.picks(ELK),
                THEM.has(Zone::Graveyard, ELK, 1),
            ]),
        Scenario::new("Martyr of Frost lets a spell resolve once its controller pays X")
            .battlefield(P0, &[FROST, Card::Island, Card::Island])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[ELK])
            .hand(P1, &[ELK])
            .actions(&[
                THEM.casts(ELK),
                ME.activates(FROST, 0),
                ME.x(1),
                Resolve,
                THEM.yes(),
                THEM.tapped(Card::Island, 3),
                Resolve,
                THEM.controls(ELK, 1),
            ]),
    ];
}
