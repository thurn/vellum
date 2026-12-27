// Generated from the card store by `just card header`: notes go below the end marker.
//! Entreat the Angels {X}{X}{W}{W}{W}
//! Sorcery
//!
//! Create X 4/4 white Angel creature tokens with flying.
//! Miracle {X}{W}{W} (You may cast this card for its miracle cost when you draw it if it's the
//! first card you drew this turn.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::EntreatTheAngels
    .abilities(&[
        Ability::spell().effect(&create_tokens_arriving(
            you(),
            &ANGEL,
            Amount::X,
            Arrival::NONE,
        )),
        Ability::miracle(),
    ])
    .casting(&[CastingOption::Miracle(mana("{X}{W}{W}"))])
    .card()
    .creating(&[&ANGEL]);
