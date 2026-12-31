// Generated from the card store by `just card header`: notes go below the end marker.
//! Progenitus {W}{W}{U}{U}{B}{B}{R}{R}{G}{G}
//! Legendary Creature — Hydra Avatar, 10/10
//!
//! Protection from everything
//! If Progenitus would be put into a graveyard from anywhere, reveal Progenitus and shuffle it into
//! its owner's library instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Progenitus
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::EVERYTHING)],
        }),
        Ability::replacing(&Replacement::this_shuffled_instead(Zone::Graveyard)).everywhere(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Progenitus under Humility goes to the graveyard when sacrificed")
                .interaction(&[Card::Humility, Card::DiabolicEdict])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[Card::Progenitus, Card::Humility, Card::Swamp, Card::Swamp],
                )
                .hand(P0, &[Card::DiabolicEdict])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::DiabolicEdict),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::Progenitus,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::Progenitus),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 2,
                    }),
                ]),
        ];
}
