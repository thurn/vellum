// Generated from the card store by `just card header`: notes go below the end marker.
//! Out of Bounds {3}{U}
//! Instant
//!
//! Assist (Another player can pay up to {3} of this spell's cost.)
//! Counter target spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OutOfBounds
    .casting(&[CastingOption::Assist])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THIS: &str = Card::OutOfBounds;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The next opponent pays for Out of Bounds, which counters the other's spell")
            .seats(3)
            .hand(P0, &[Prop::Vanilla])
            .battlefield(P0, &[Card::Island; 2])
            .hand(P1, &[THIS])
            .battlefield(P1, &[Card::Island])
            .battlefield(P2, &[Card::Island; 4])
            .actions(&[
                ME.casts(Prop::Vanilla),
                THEM.casts(THIS),
                Player(P2).chooses_number(3),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.tapped(Card::Island, 1),
                Player(P2).tapped(Card::Island, 3),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.controls(Prop::Vanilla, 0),
            ]),
        Scenario::new("The caster of Out of Bounds may ask nobody")
            .hand(P0, &[Prop::Vanilla])
            .battlefield(P0, &[Card::Island; 5])
            .hand(P1, &[THIS])
            .battlefield(P1, &[Card::Island; 4])
            .actions(&[
                ME.casts(Prop::Vanilla),
                THEM.casts(THIS),
                THEM.answers(DecisionKind::ChooseObject, Pick::Done),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.tapped(Card::Island, 4),
                ME.tapped(Card::Island, 2),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
