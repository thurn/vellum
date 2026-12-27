// Generated from the card store by `just card header`: notes go below the end marker.
//! Thopter Assembly {6}
//! Artifact Creature — Thopter, 5/5
//!
//! Flying
//! At the beginning of your upkeep, if you control no Thopters other than this creature, return
//! this creature to its owner's hand and create five 1/1 colorless Thopter artifact creature tokens
//! with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thopter Assembly
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ThopterAssembly
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Thopter),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ])))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&sequence(&[
                return_to_hand(this()),
                create_tokens(you(), &THOPTER, 5),
            ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card()
    .creating(&[&THOPTER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
