// Generated from the card store by `just card header`: notes go below the end marker.
//! Oblivion Ring {2}{W}
//! Enchantment
//!
//! When this enchantment enters, exile another target nonland permanent.
//! When this enchantment leaves the battlefield, return the exiled card to the battlefield under
//! its owner's control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OblivionRing
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::LAND)),
                )
                .other(),
            )
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_battlefield(exiled_with_this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Daring Demolition destroying a creature leaves the card under Oblivion Ring exiled",
    )
    .interaction(&[
        Card::DaringDemolition,
        Card::ChildOfAlara,
        Card::TamiyoFieldResearcher,
    ])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            "Plains",
            "Plains",
            "Island",
            "Island",
            "Forest",
            "Forest",
            "Hill Giant",
            "Child of Alara",
        ],
    )
    .hand(P0, &["Tamiyo, Field Researcher"])
    .library(P0, &["Island"; 20])
    .battlefield(
        P1,
        &[
            "Swamp", "Swamp", "Swamp", "Swamp", "Plains", "Plains", "Plains", "Plains", "Memnite",
        ],
    )
    .hand(P1, &["Daring Demolition", "Oblivion Ring"])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::cast(P0, "Tamiyo, Field Researcher"),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::cast(P1, "Oblivion Ring"),
        Action::choose(P1, DecisionKind::Target, "Tamiyo, Field Researcher"),
        Action::cast(P1, "Daring Demolition"),
        Action::choose(P1, DecisionKind::Target, "Child of Alara"),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 2,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some("Daring Demolition"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Child of Alara"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some("Oblivion Ring"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some("Memnite"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Hill Giant"),
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: "Tamiyo, Field Researcher",
            count: 1,
        }),
    ])];
}
