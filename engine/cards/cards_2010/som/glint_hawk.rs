// Generated from the card store by `just card header`: notes go below the end marker.
//! Glint Hawk {W}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature enters, sacrifice it unless you return an artifact you control to its owner's
//! hand.
// End of the generated card header.
// Provisional (unread 96ac2df11afd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlintHawk
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        may_choose(
            you(),
            permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            Prompt::new(Purpose::ReturnToHandCost)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
        if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("testglinthawkdonotchooseartifactcontrolled")
            .titled("Glint Hawk is sacrificed when its controller declines to return an artifact")
            .interaction(&["Relic of Progenitus"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Plains", "Plains", "Relic of Progenitus"])
            .hand(P0, &["Glint Hawk"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Glint Hawk"),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::YesNo, Pick::No),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Glint Hawk",
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Glint Hawk"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some("Relic of Progenitus"),
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Relic of Progenitus",
                    count: 1,
                }),
            ])];
}
