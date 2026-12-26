// Generated from the card store by `just card header`: notes go below the end marker.
//! Offspring's Revenge {2}{R}{W}{B}
//! Enchantment
//!
//! At the beginning of combat on your turn, exile target red, white, or black creature card from
//! your graveyard. Create a token that's a copy of that card, except it's 1/1. It gains haste until
//! your next turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OffspringsRevenge
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Colors(Colors::RED),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Colors(Colors::WHITE),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Colors(Colors::BLACK),
                    ]),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                create_copy_except(you(), those(), ExceptIx::new(0)),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::UntilYourNextTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .excepts(&[CopyException(&[CopyChange::PowerToughness(1, 1)])])
    .card();
