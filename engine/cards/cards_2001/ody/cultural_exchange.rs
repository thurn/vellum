// Generated from the card store by `just card header`: notes go below the end marker.
//! Cultural Exchange {4}{U}{U}
//! Sorcery
//!
//! Choose any number of creatures target player controls. Choose the same number of creatures
//! another target player controls. Those players exchange control of those creatures. (This effect
//! lasts indefinitely.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CulturalExchange
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(2, TargetKind::Player, Filter::Any))
        .effect(&exchange_chosen_control(
            target_player(),
            Filter::Types(Types::CREATURE),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("one creature of each player changes sides")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Card::GrizzlyBears, Card::HillGiant])
            .hand(P0, &[Card::CulturalExchange])
            .actions(&[
                ME.casts(Card::CulturalExchange),
                ME.targets_player(ME),
                Resolve,
                ME.picks_up_to(Prop::Vanilla),
                ME.picks(Card::HillGiant),
                ME.controls(Card::HillGiant, 1),
                ME.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::Vanilla, 1),
                THEM.controls(Card::GrizzlyBears, 1),
            ])];
}
