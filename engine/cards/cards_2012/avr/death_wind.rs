// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Wind {X}{B}
//! Instant
//!
//! Target creature gets -X/-X until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathWind
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Death Wind with X of 0 changes nothing")
            .hand(P0, &[Card::DeathWind])
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                ME.casts(Card::DeathWind),
                ME.x(0),
                Resolve,
                THEM.pt(Prop::GreenWhiteCreature, 3, 3),
            ]),
        // The -2/-2 lasts through the turn it was cast and is gone in the next turn.
        Scenario::new("Death Wind's -X/-X ends with the turn")
            .hand(P0, &[Card::DeathWind])
            .battlefield(P0, &[Card::Swamp; 3])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                ME.casts(Card::DeathWind),
                ME.x(2),
                Resolve,
                THEM.pt(Prop::GreenWhiteCreature, 1, 1),
                ME.passes(),
                advance_to(1, TurnStep::End),
                THEM.pt(Prop::GreenWhiteCreature, 1, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.pt(Prop::GreenWhiteCreature, 3, 3),
            ]),
    ];
}
