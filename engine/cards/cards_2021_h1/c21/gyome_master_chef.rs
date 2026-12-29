// Generated from the card store by `just card header`: notes go below the end marker.
//! Gyome, Master Chef {2}{B}{G}
//! Legendary Creature — Troll Warlock, 5/3
//!
//! Trample
//! At the beginning of your end step, create a number of Food tokens equal to the number of
//! nontoken creatures you had enter the battlefield under your control this turn.
//! {1}, Sacrifice a Food: Target creature gains indestructible until end of turn. Tap it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::GyomeMasterChef
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
            &create_tokens_arriving(
                you(),
                &FOOD,
                Amount::Tally(
                    Players::You,
                    Tally::EnteredMatching(&Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Token),
                    ])),
                    Span::ThisTurn,
                ),
                Arrival::NONE,
            ),
        ),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Food))],
        ))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(target()),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&FOOD]);
