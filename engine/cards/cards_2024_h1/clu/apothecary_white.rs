// Generated from the card store by `just card header`: notes go below the end marker.
//! Apothecary White {3}{W}
//! Legendary Creature — Human Cleric, 3/4
//!
//! Vigilance
//! Whenever you attack, you create a Food token for each player being attacked. (It's an artifact
//! with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! {W}, {T}, Tap X untapped Foods you control: Create X 1/1 white Human creature tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;
use vellum_card::phrases::PLAYERS_BEING_ATTACKED;

static HUMAN: CardDef = Token::HumanToken.card();

pub static CARD: CardDef = Printed::ApothecaryWhite
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&create_tokens_arriving(
            you(),
            &FOOD,
            PLAYERS_BEING_ATTACKED,
            Arrival::NONE,
        )),
        Ability::activated(Cost::of(
            mana("{W}"),
            &[
                CostPart::TAP,
                CostPart::tap_x(Filter::All(&[
                    Filter::Subtype(Subtype::Food),
                    Filter::Whose(&Players::You),
                ])),
            ],
        ))
        .effect(&create_tokens_arriving(
            you(),
            &HUMAN,
            Amount::X,
            Arrival::NONE,
        )),
    ])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&FOOD, &HUMAN]);
