// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaze of Justice {W}
//! Sorcery
//!
//! As an additional cost to cast this spell, tap three untapped white creatures you control.
//! Exile target creature.
//! Flashback {5}{W} (You may cast this card from your graveyard for its flashback cost and any
//! additional costs. Then exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GazeOfJustice
    .additional_cost(&[CostPart::tap_n(
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::WHITE),
            Filter::Whose(&Players::You),
        ]),
        3,
    )])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&exile(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{W}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Gaze of Justice taps three white creatures to exile one")
        .hand(P0, &[Card::GazeOfJustice])
        .battlefield(
            P0,
            &[
                Prop::GreenWhiteCreature,
                Prop::GreenWhiteCreature,
                Prop::GreenWhiteCreature,
                Card::Plains,
            ],
        )
        .battlefield(P1, &[Prop::Vanilla])
        .actions(&[
            ME.casts(Card::GazeOfJustice),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.tapped(Prop::GreenWhiteCreature, 3),
            THEM.has(Zone::Exile, Prop::Vanilla, 1),
        ])];
}
