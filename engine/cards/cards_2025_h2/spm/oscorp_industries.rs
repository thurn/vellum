// Generated from the card store by `just card header`: notes go below the end marker.
//! Oscorp Industries
//! Land
//!
//! This land enters tapped.
//! When this land enters from a graveyard, you lose 2 life.
//! {T}: Add {U}, {B}, or {R}.
//! Mayhem (You may play this card from your graveyard if you discarded it this turn. Timing rules
//! still apply.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OscorpIndustries
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::of(
            TriggerEvent::EntersFrom(Zone::Graveyard),
            vellum_card::Subject::This,
        ))
        .effect(&lose_life(you(), 2)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1110,
            amount: 1,
        }),
        Ability::MAYHEM_LAND,
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Oscorp Industries discarded to Thought Courier is played with mayhem")
                .interaction(&[Card::ThoughtCourier])
                .seed(0)
                .at(1, P0, TurnStep::Untap)
                .battlefield(P0, &[Card::ThoughtCourier])
                .hand(P0, &[Card::OscorpIndustries])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::activate(P0, Card::ThoughtCourier, 0),
                    Action::choose(P0, DecisionKind::ChooseObject, Card::OscorpIndustries),
                    Action::pass(P0),
                    Action::PlayLand {
                        player: P0,
                        card: Card::OscorpIndustries,
                    },
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 18,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::OscorpIndustries,
                        count: 1,
                    }),
                ]),
        ];
}
