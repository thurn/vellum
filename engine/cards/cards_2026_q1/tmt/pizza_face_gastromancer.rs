// Generated from the card store by `just card header`: notes go below the end marker.
//! Pizza Face, Gastromancer {3}{B}{G}
//! Legendary Artifact Creature — Food Mutant, 2/4
//!
//! When Pizza Face enters, create a Food token.
//! Disappear — At the beginning of your end step, if a permanent left the battlefield under your
//! control this turn, put three +1/+1 counters on up to one other target artifact or creature. If
//! it isn't a creature, it becomes a 0/0 Mutant creature in addition to its other types.
//! {10}, {T}, Sacrifice Pizza Face: You gain 15 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::PizzaFaceGastromancer
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                )
                .other(),
            )
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 3),
                if_then(
                    Condition::Not(&Condition::Is(target(), Filter::Types(Types::CREATURE))),
                    &modify(
                        target(),
                        &[
                            Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                            Modification::AddTypes(Types::CREATURE),
                            Modification::AddSubtype(Subtype::Mutant),
                        ],
                        Duration::Indefinite,
                    ),
                ),
            ])),
        Ability::activated(Cost::of(
            mana("{10}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&gain_life(you(), 15)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Disappear")])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
