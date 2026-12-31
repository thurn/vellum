// Generated from the card store by `just card header`: notes go below the end marker.
//! Drake Familiar {1}{U}
//! Creature — Drake, 2/1
//!
//! Flying
//! When this creature enters, sacrifice it unless you return an enchantment to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrakeFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        may_choose(
            you(),
            permanents(Filter::Types(Types::ENCHANTMENT)),
            Prompt::new(Purpose::ReturnToHandCost)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
        if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("testdrakefamiliardonotchooseenchantment")
        .titled(
            "Drake Familiar is sacrificed when its controller declines to return an enchantment",
        )
        .interaction(&["Propaganda"])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &["Island", "Island"])
        .hand(P0, &["Drake Familiar"])
        .library(P0, &["Island"; 20])
        .battlefield(P1, &["Propaganda"])
        .library(P1, &["Island"; 20])
        .actions(&[
            Action::cast(P0, "Drake Familiar"),
            Action::answer(P0, DecisionKind::YesNo, Pick::No),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Drake Familiar",
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some("Drake Familiar"),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Hand,
                card: Some("Propaganda"),
                count: 0,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: "Propaganda",
                count: 1,
            }),
        ])];
}
