// Generated from the card store by `just card header`: notes go below the end marker.
//! Dirgur Island Dragon {5}{U}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//!
//! Skimming Strike {1}{U}
//! Instant — Omen
//!
//! Tap up to one target creature. Draw a card. (Then shuffle this card into its owner's library.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DirgurIslandDragon,
    PrintedShape::DirgurIslandDragon,
    &[
        Printed::DirgurIslandDragon
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::ward(Cost::mana(mana("{2}")))]),
        Printed::SkimmingStrike.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&sequence(&[Effect::Tap(target()), draw(you(), 1)]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("testgraveyardcast")
        .titled("an Omen cast from the graveyard with Kess is shuffled into its owner's library")
        .interaction(&["Kess, Dissident Mage"])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &["Island", "Island", "Kess, Dissident Mage"])
        .graveyard(P0, &["Dirgur Island Dragon"])
        .library(P0, &["Island"; 20])
        .battlefield(P1, &["Bear Cub"])
        .library(P1, &["Island"; 20])
        .actions(&[
            Action::pass(P0),
            Action::pass(P0),
            Action::Cast {
                player: P0,
                card: "Dirgur Island Dragon",
                face: FaceIx::BACK,
                costs: Castings::NONE,
            },
            Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
            Action::choose(P0, DecisionKind::Target, "Bear Cub"),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Library,
                card: Some("Dirgur Island Dragon"),
                count: 1,
            }),
        ])];
}
