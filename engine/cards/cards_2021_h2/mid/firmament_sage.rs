// Generated from the card store by `just card header`: notes go below the end marker.
//! Firmament Sage {3}{U}
//! Creature — Human Wizard, 2/3
//!
//! If it's neither day nor night, it becomes day as this creature enters.
//! Whenever day becomes night or night becomes day, draw a card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirmamentSage
    .abilities(&[
        Ability::replacing(&Replacement::BECOMES_DAY_AS_ENTERS),
        Ability::triggered(&Trigger::DAY_NIGHT_CHANGES).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAGE: &str = Card::FirmamentSage;

    pub const SCENARIOS: &[Scenario] = &[
        // A turn without spells makes it night and draws a card; the opponent's turn with two
        // spells makes it day again and draws another.
        Scenario::new("Night becoming day after two spells draws a card")
            .day()
            .battlefield(P0, &[SAGE])
            .hand(P1, &[Prop::ColorlessCreature, Prop::ColorlessCreature])
            .library(P0, &[Card::Island; 3])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                it_is(TimeOfDay::Night),
                stack(1),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Prop::ColorlessCreature),
                Resolve,
                THEM.casts(Prop::ColorlessCreature),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                it_is(TimeOfDay::Day),
                stack(1),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
