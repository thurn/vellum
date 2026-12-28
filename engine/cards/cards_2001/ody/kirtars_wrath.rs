// Generated from the card store by `just card header`: notes go below the end marker.
//! Kirtar's Wrath {4}{W}{W}
//! Sorcery
//!
//! Destroy all creatures. They can't be regenerated.
//! Threshold — If there are seven or more cards in your graveyard, instead destroy all creatures,
//! then create two 1/1 white Spirit creature tokens with flying. Creatures destroyed this way can't
//! be regenerated.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kirtar's Wrath

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

const WRATH: Effect = destroy_without_regeneration(permanents(Filter::Types(Types::CREATURE)));

pub static CARD: CardDef = Printed::KirtarsWrath
    .abilities(&[Ability::spell().effect(&if_else(
        THRESHOLD,
        &sequence(&[WRATH, create_tokens(you(), &SPIRIT, 2)]),
        &WRATH,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card()
    .creating(&[&SPIRIT]);
