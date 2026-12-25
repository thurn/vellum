// Generated from the card store by `just card header`: notes go below the end marker.
//! Wingmate Roc {3}{W}{W}
//! Creature — Bird, 3/4
//!
//! Flying
//! Raid — When this creature enters, if you attacked this turn, create a 3/4 white Bird creature
//! token with flying.
//! Whenever this creature attacks, you gain 1 life for each attacking creature.
// End of the generated card header.
// Provisional (unread 0ec1253764c0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wingmate Roc
static BIRD: CardDef = Token::BirdTokenW34.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::WingmateRoc
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &BIRD, 1)),
        whenever_attacks(&Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ]))),
        }),
    ])
    .card()
    .creating(&[&BIRD]);
