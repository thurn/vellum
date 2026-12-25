// Generated from the card store by `just card header`: notes go below the end marker.
//! The Mycotyrant {1}{B}{G}
//! Legendary Creature — Elder Fungus, */*
//!
//! Trample
//! The Mycotyrant's power and toughness are each equal to the number of creatures you control that
//! are Fungi and/or Saprolings.
//! At the beginning of your end step, create X 1/1 black Fungus creature tokens with "This token
//! can't block," where X is the number of times you descended this turn. (You descend each time a
//! permanent card is put into your graveyard from anywhere.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: The Mycotyrant
static FUNGUS: CardDef = Token::FungusToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

const FUNGI_AND_SAPROLINGS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Fungus),
        Filter::Subtype(Subtype::Saproling),
    ]),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::TheMycotyrant
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&FUNGI_AND_SAPROLINGS, &FUNGI_AND_SAPROLINGS)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
            &create_tokens_arriving(
                you(),
                &FUNGUS,
                Amount::Tally(Players::You, Tally::Descended, Span::ThisTurn),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&FUNGUS]);
