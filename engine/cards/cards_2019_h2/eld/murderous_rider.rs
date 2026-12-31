// Generated from the card store by `just card header`: notes go below the end marker.
//! Murderous Rider {1}{B}{B}
//! Creature — Zombie Knight, 2/3
//!
//! Lifelink
//! When this creature dies, put it on the bottom of its owner's library.
//!
//! Swift End {1}{B}{B}
//! Instant — Adventure
//!
//! Destroy target creature or planeswalker. You lose 2 life. (Then exile this card. You may cast
//! the creature later from exile.)
// End of the generated card header.
// Provisional (unread a081f8458d07, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MurderousRider,
    PrintedShape::MurderousRider,
    &[
        Printed::MurderousRider
            .keywords(Keywords::LIFELINK)
            .abilities(
                &[Ability::triggered(&Trigger::DIES).effect(&put_into_library(
                    that_card_from_your_graveyard(),
                    LibraryPosition::Bottom,
                ))],
            ),
        Printed::SwiftEnd.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&sequence(&[destroy(target()), lose_life(you(), 2)]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Murderous Rider goes to the bottom of its owner's library when Murder kills it",
    )
    .interaction(&[Card::Murder])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &["Murderous Rider"])
    .library(P0, &["Island"; 20])
    .battlefield(P1, &["Swamp", "Swamp", "Swamp"])
    .hand(P1, &["Murder"])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::cast(P1, "Murder"),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: "Murderous Rider",
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Murderous Rider"),
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Library,
            card: Some("Murderous Rider"),
            count: 1,
        }),
    ])];
}
