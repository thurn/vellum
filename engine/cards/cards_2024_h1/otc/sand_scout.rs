// Generated from the card store by `just card header`: notes go below the end marker.
//! Sand Scout {1}{W}
//! Creature — Human Scout, 2/2
//!
//! When this creature enters, if an opponent controls more lands than you, search your library for
//! a Desert card, put it onto the battlefield tapped, then shuffle.
//! Whenever one or more land cards are put into your graveyard from anywhere, create a 1/1 red,
//! green, and white Sand Warrior creature token. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sand Scout
static SAND_WARRIOR: CardDef = Token::SandWarriorToken.card();

pub static CARD: CardDef = Printed::SandScout
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
                Comparison::MoreThan,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
            ))
            .effect(&search(
                you(),
                Filter::Subtype(Subtype::Desert),
                Found::OntoBattlefieldTapped,
            )),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                    vellum_card::Subject::A(Filter::Types(Types::LAND)),
                )
                .whose(Players::You)
                .batched()
            },
        )
        .triggers_once_each_turn()
        .effect(&create_tokens(you(), &SAND_WARRIOR, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&SAND_WARRIOR]);
