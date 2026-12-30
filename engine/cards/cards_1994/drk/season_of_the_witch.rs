// Generated from the card store by `just card header`: notes go below the end marker.
//! Season of the Witch {B}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, sacrifice this enchantment unless you pay 2 life.
//! At the beginning of the end step, destroy all untapped creatures that didn't attack this turn,
//! except for creatures that couldn't attack.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeasonOfTheWitch
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::Life(2)]),
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(&destroy(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Tapped),
                Filter::Not(&Filter::AttackedThisTurn),
                Filter::CouldHaveAttackedThisTurn,
            ])),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SEASON: &str = Card::SeasonOfTheWitch;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Only a creature that could have attacked and didn't is destroyed")
            .interaction(&[Card::WallOfStone])
            .battlefield(
                P0,
                &[
                    SEASON,
                    Prop::GreenCreature,
                    Card::WallOfStone,
                    Prop::Vanilla,
                ],
            )
            .permanents(P0, &[Permanent::new(Prop::Flier).sick()])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.attacks_with(Prop::Vanilla),
                ME.done_attacking(),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ME.controls(Card::WallOfStone, 1),
                ME.controls(Prop::Vanilla, 1),
                ME.controls(Prop::Flier, 1),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
        Scenario::new("A creature that needs two others to attack couldn't with only one")
            .interaction(&[Card::OrcishConscripts])
            .battlefield(P0, &[SEASON, Card::OrcishConscripts, Prop::Vanilla])
            .actions(&[
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(Card::OrcishConscripts, 1),
                ME.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("A creature that needs two others to attack could with two")
            .interaction(&[Card::OrcishConscripts])
            .battlefield(
                P0,
                &[SEASON, Card::OrcishConscripts, Prop::Vanilla, Prop::Flier],
            )
            .actions(&[
                ME.attacks_with(Prop::Vanilla),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Graveyard, Card::OrcishConscripts, 1),
                ME.has(Zone::Graveyard, Prop::Flier, 1),
                ME.controls(Prop::Vanilla, 1),
            ]),
    ];
}
