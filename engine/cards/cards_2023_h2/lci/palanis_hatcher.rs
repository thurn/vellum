// Generated from the card store by `just card header`: notes go below the end marker.
//! Palani's Hatcher {3}{R}{G}
//! Creature — Dinosaur, 5/3
//!
//! Other Dinosaurs you control have haste.
//! When this creature enters, create two 0/1 green Dinosaur Egg creature tokens.
//! At the beginning of combat on your turn, if you control one or more Eggs, sacrifice an Egg, then
//! create a 3/3 green Dinosaur creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Palani's Hatcher
static DINOSAUR_EGG: CardDef = Token::DinosaurEggToken.card();
static DINOSAUR: CardDef = Token::DinosaurTokenG.card();

pub static CARD: CardDef = Printed::PalanisHatcher
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Dinosaur),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        when_enters(&create_tokens(you(), &DINOSAUR_EGG, 2)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Egg),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                sacrifice_chosen(you(), Filter::Subtype(Subtype::Egg), 1),
                create_tokens(you(), &DINOSAUR, 1),
            ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Then])])
    .card()
    .creating(&[&DINOSAUR_EGG, &DINOSAUR]);
