// Generated from the card store by `just card header`: notes go below the end marker.
//! Blur {2}{U}
//! Instant
//!
//! Exile target creature you control, then return that card to the battlefield under its owner's
//! control.
//! Draw a card.
// End of the generated card header.
// Provisional (unread b2df1758478d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Blur
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&onto_battlefield(those())),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop]).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("blinking a creature ends Spatial Binding's ban on it")
                .interaction(&["Ertai's Familiar", "Spatial Binding"])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        "Spatial Binding",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                    ],
                )
                .hand(P0, &["Ertai's Familiar", "Blur"])
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::cast(P0, "Ertai's Familiar"),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::activate(P0, "Spatial Binding", 0),
                    Action::choose(P0, DecisionKind::Target, "Ertai's Familiar"),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Blur"),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 7,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Ertai's Familiar",
                        count: 0,
                    }),
                ]),
        ];
}
