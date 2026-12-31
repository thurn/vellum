// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Confluence {2}{R}{R}
//! Sorcery
//!
//! Choose three. You may choose the same mode more than once.
//! • Fiery Confluence deals 1 damage to each creature.
//! • Fiery Confluence deals 2 damage to each opponent.
//! • Destroy target artifact.
// End of the generated card header.
// Provisional (unread c26fd7822969, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieryConfluence
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::exactly(3),
            &[
                Mode::new(
                    &Effect::DealDamage {
                        to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                        amount: Amount::Fixed(1),
                    },
                    &[],
                ),
                Mode::new(
                    &Effect::DealDamage {
                        to: Recipients::Players(each_opponent()),
                        amount: Amount::Fixed(2),
                    },
                    &[],
                ),
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::Types(Types::ARTIFACT),
                    )],
                ),
            ],
        )
        .repeating(),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Shadowbane prevents only one of Fiery Confluence's three instances of damage",
    )
    .interaction(&["Shadowbane"])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &["Plains", "Plains"])
    .hand(P0, &["Shadowbane"])
    .library(
        P0,
        &[
            "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
            "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
            "Island", "Island", "Island", "Island",
        ],
    )
    .battlefield(P1, &["Mountain", "Mountain", "Mountain", "Mountain"])
    .hand(
        P1,
        &["Fiery Confluence", "Fiery Confluence", "Fiery Confluence"],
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
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P1, "Fiery Confluence"),
        Action::answer(P1, DecisionKind::Mode, Pick::Number { n: 1 }),
        Action::answer(P1, DecisionKind::Mode, Pick::Number { n: 1 }),
        Action::answer(P1, DecisionKind::Mode, Pick::Number { n: 1 }),
        Action::cast(P0, "Shadowbane"),
        Action::choose(P0, DecisionKind::ChooseObject, "Fiery Confluence"),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 2,
            step: TurnStep::PostcombatMain,
        },
        Action::assert(Assertion::Life {
            player: P0,
            life: 16,
        }),
    ])];
}
