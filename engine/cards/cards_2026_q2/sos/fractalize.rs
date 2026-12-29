// Generated from the card store by `just card header`: notes go below the end marker.
//! Fractalize {X}{U}
//! Instant
//!
//! Until end of turn, target creature becomes a green and blue Fractal with base power and
//! toughness each equal to X plus 1. (It loses all other colors and creature types.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fractalize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Plus(1, &Amount::X), &Amount::Plus(1, &Amount::X)),
                Modification::SetColors(Colors::GREEN.union(Colors::BLUE)),
                Modification::SetSubtype(Subtype::Fractal),
            ],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FRACTALIZE: &str = Card::Fractalize;
    const VAULT: &str = Card::Mutavault;

    pub const SCENARIOS: &[Scenario] = &[
        // The counter still applies on top of the new base 4/4.
        Scenario::new("Fractalize sets base stats under a +1/+1 counter")
            .hand(P0, &[FRACTALIZE])
            .battlefield(P0, &[Card::Island; 4])
            .permanents(
                P1,
                &[Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 1)],
            )
            .actions(&[
                ME.casts(FRACTALIZE),
                ME.x(3),
                Resolve,
                THEM.pt(Prop::Vanilla, 5, 5),
                THEM.has_subtype(Prop::Vanilla, Subtype::Fractal, true),
            ]),
        // A creature land loses its creature types for Fractal and, once the turn ends, is a
        // land with no creature type again.
        Scenario::new("Fractalize turns an animated land into a Fractal until end of turn")
            .interaction(&[VAULT])
            .hand(P0, &[FRACTALIZE])
            .battlefield(
                P0,
                &[
                    VAULT,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.activates(VAULT, 1),
                Resolve,
                ME.casts(FRACTALIZE),
                ME.x(2),
                Resolve,
                ME.pt(VAULT, 3, 3),
                ME.has_subtype(VAULT, Subtype::Fractal, true),
                ME.has_subtype(VAULT, Subtype::Dryad, false),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                ME.creature(VAULT, false),
                ME.has_subtype(VAULT, Subtype::Fractal, false),
            ]),
    ];
}
