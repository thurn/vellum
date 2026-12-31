// Generated from the card store by `just card header`: notes go below the end marker.
//! Keranos, God of Storms {3}{U}{R}
//! Legendary Enchantment Creature — God, 6/5
//!
//! Indestructible
//! As long as your devotion to blue and red is less than seven, Keranos isn't a creature.
//! Reveal the first card you draw on each of your turns. Whenever you reveal a land card this way,
//! draw a card. Whenever you reveal a nonland card this way, Keranos deals 3 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Subject;

const REVEALED_LAND: Trigger =
    Trigger::of(TriggerEvent::RevealFirstDrawOnYourTurn, Subject::A(land()));

const REVEALED_NONLAND: Trigger = Trigger::of(
    TriggerEvent::RevealFirstDrawOnYourTurn,
    Subject::A(nonland()),
);

pub static CARD: CardDef = Printed::KeranosGodOfStorms
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        not_creature_below_devotion(Colors::BLUE.union(Colors::RED), 7),
        Ability::triggered(&REVEALED_LAND).effect(&draw(you(), 1)),
        Ability::triggered(&REVEALED_NONLAND)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Keranos ignores Peek's draw when Keranos arrived after the turn's first draw",
    )
    .interaction(&[Card::Peek, Card::SilvercoatLion])
    .seed(0)
    .at(1, P0, TurnStep::Untap)
    .library(P0, &[Card::Island; 20])
    .battlefield(
        P1,
        &[
            Card::Mountain,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .hand(P1, &[Card::KeranosGodOfStorms, Card::Peek])
    .library(
        P1,
        &[
            Card::SilvercoatLion,
            Card::SilvercoatLion,
            Card::SilvercoatLion,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .actions(&[
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::cast(P1, Card::KeranosGodOfStorms),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::cast(P1, Card::Peek),
        Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
        Action::AdvanceTo {
            turn: 2,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Controls {
            player: P1,
            card: Card::KeranosGodOfStorms,
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(Card::Peek),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Hand,
            card: Some(Card::SilvercoatLion),
            count: 2,
        }),
        Action::assert(Assertion::Life {
            player: P0,
            life: 20,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 20,
        }),
    ])];
}
