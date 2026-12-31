// Generated from the card store by `just card header`: notes go below the end marker.
//! No Mercy {2}{B}{B}
//! Enchantment
//!
//! Whenever a creature deals damage to you, destroy it.
// End of the generated card header.
// Provisional (unread df76ce676eaf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::NoMercy
    .abilities(&[Ability::triggered(&Trigger::deals_damage_to(
        Subject::A(Filter::Types(Types::CREATURE)),
        Players::You,
        false,
    ))
    .effect(&destroy(that_card()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("No Mercy destroys the Grappler Spider that damaged its controller")
                .interaction(&[Card::GrapplerSpider])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Grappler Spider"])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::NoMercy])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::choose(P0, DecisionKind::Attacker, "Grappler Spider"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 18,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Grappler Spider",
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Grappler Spider"),
                        count: 1,
                    }),
                ]),
        ];
}
