// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrangler of the Damned {3}{W}{U}
//! Creature — Human Soldier, 1/4
//!
//! Flash
//! At the beginning of your end step, if you haven't cast a spell from your hand this turn, create
//! a 2/2 white Spirit creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If you haven't cast a spell from your hand this turn".
const NONE_FROM_HAND: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::SpellsCastFromHand, Span::ThisTurn),
    Comparison::Equal,
    Amount::Fixed(0),
);

static SPIRIT: CardDef = Token::SpiritTokenW22.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::WranglerOfTheDamned
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&NONE_FROM_HAND)
            .effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
