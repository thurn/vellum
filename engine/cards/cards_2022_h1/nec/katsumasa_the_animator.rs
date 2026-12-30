// Generated from the card store by `just card header`: notes go below the end marker.
//! Katsumasa, the Animator {2}{U}{U}
//! Legendary Creature — Moonfolk Artificer, 3/3
//!
//! Flying
//! {2}{U}: Until end of turn, target noncreature artifact you control becomes an artifact creature
//! and gains flying. If it's not a Vehicle, it has base power and toughness 1/1 until end of turn.
//! At the beginning of your upkeep, put a +1/+1 counter on each of up to three target noncreature
//! artifacts.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::KatsumasaTheAnimator
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                        Modification::AddKeywords(Keywords::FLYING),
                    ],
                    Duration::EndOfTurn,
                ),
                if_then(
                    Condition::Not(&Condition::Is(
                        Objects::Target(SpecIx::new(0)),
                        Filter::Subtype(Subtype::Vehicle),
                    )),
                    &modify(
                        target(),
                        &[Modification::SetBasePt(
                            &Amount::Fixed(1),
                            &Amount::Fixed(1),
                        )],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::up_to(
                3,
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KATSUMASA: &str = Card::KatsumasaTheAnimator;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an animated Vehicle keeps its printed power and toughness")
                .interaction(&[Card::SmugglersCopter])
                .battlefield(
                    P0,
                    &[
                        KATSUMASA,
                        Card::SmugglersCopter,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .actions(&[
                    ME.activates(KATSUMASA, 0),
                    Resolve,
                    ME.creature(Card::SmugglersCopter, true),
                    ME.pt(Card::SmugglersCopter, 3, 3),
                ]),
        ];
}
