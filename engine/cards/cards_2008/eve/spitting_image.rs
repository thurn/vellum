// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitting Image {4}{G/U}{G/U}
//! Sorcery
//!
//! Create a token that's a copy of target creature.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpittingImage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&create_copy(you(), target()))])
    .casting(&[CastingOption::Retrace])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("A token that phased out phases back in")
        .interaction(&["Tolarian Drake"])
        .seed(0)
        .battlefield(P0, &["Island", "Island", "Island"])
        .hand(P0, &["Tolarian Drake"])
        .library(
            P0,
            &[
                "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                "Island", "Island", "Island", "Island",
            ],
        )
        .battlefield(
            P1,
            &["Forest", "Forest", "Forest", "Forest", "Forest", "Forest"],
        )
        .hand(P1, &["Spitting Image"])
        .library(
            P1,
            &[
                "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                "Island", "Island", "Island", "Island",
            ],
        )
        .actions(&[
            Action::cast(P0, "Tolarian Drake"),
            Action::cast(P1, "Spitting Image"),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 6,
                step: TurnStep::PrecombatMain,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Tolarian Drake",
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some("Spitting Image"),
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: "Tolarian Drake",
                count: 1,
            }),
        ])];
}
