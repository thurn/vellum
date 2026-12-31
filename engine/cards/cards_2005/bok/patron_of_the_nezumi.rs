// Generated from the card store by `just card header`: notes go below the end marker.
//! Patron of the Nezumi {5}{B}{B}
//! Legendary Creature — Spirit, 6/6
//!
//! Rat offering (You may cast this spell any time you could cast an instant by sacrificing a Rat
//! and paying the difference in mana costs between this and the sacrificed Rat. Mana cost includes
//! color.)
//! Whenever a permanent is put into an opponent's graveyard, that player loses 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatronOfTheNezumi
    .casting(&[CastingOption::offering(&[CostPart::sacrifice(
        Filter::Subtype(Subtype::Rat),
    )])])
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PutIntoGraveyard {
                    from: Some(Zone::Battlefield),
                },
                vellum_card::Subject::A(Filter::Any),
            )
            .whose(Players::EachOpponent)
        },
    )
    .effect(&lose_life(that_player(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("A Rat offering reduces the Patron's cost")
        .interaction(&["Kuro's Taken"])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                "Swamp",
                "Swamp",
                "Swamp",
                "Swamp",
                "Swamp",
                "Swamp",
                "Swamp",
                "Swamp",
                "Kuro's Taken",
            ],
        )
        .hand(P0, &["Patron of the Nezumi"])
        .library(
            P0,
            &[
                "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                "Island", "Island", "Island", "Island",
            ],
        )
        .library(
            P1,
            &[
                "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                "Island", "Island", "Island", "Island",
            ],
        )
        .actions(&[
            Action::pass(P0),
            Action::pass(P0),
            Action::Cast {
                player: P0,
                card: "Patron of the Nezumi",
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some("Kuro's Taken"),
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Patron of the Nezumi",
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: "Swamp",
                count: 5,
            }),
            Action::assert(Assertion::Tapped {
                player: P1,
                card: "Swamp",
                count: 0,
            }),
        ])];
}
