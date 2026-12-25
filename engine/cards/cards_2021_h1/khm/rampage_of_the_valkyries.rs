// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampage of the Valkyries {3}{W}{B}
//! Enchantment
//!
//! When this enchantment enters, create a 4/4 white Angel creature token with flying and vigilance.
//! Whenever an Angel you control dies, each other player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread c430f23f7cc4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rampage of the Valkyries
static ANGEL: CardDef = Token::AngelToken
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Angel),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RampageOfTheValkyries
    .abilities(&[
        when_enters(&create_tokens(you(), &ANGEL, 1)),
        Ability::triggered(&TRIGGER_1).effect(&sacrifice_chosen(
            Players::EachOther(&Players::You),
            Filter::Types(Types::CREATURE),
            1,
        )),
    ])
    .card()
    .creating(&[&ANGEL]);
