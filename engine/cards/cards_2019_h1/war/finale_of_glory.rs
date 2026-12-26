// Generated from the card store by `just card header`: notes go below the end marker.
//! Finale of Glory {X}{W}{W}
//! Sorcery
//!
//! Create X 2/2 white Soldier creature tokens with vigilance. If X is 10 or more, also create X 4/4
//! white Angel creature tokens with flying and vigilance.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Finale of Glory
static SOLDIER: CardDef = Token::SoldierTokenW22.keywords(Keywords::VIGILANCE).card();
static ANGEL: CardDef = Token::AngelToken
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();

pub static CARD: CardDef = Printed::FinaleOfGlory
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens_arriving(you(), &SOLDIER, Amount::X, Arrival::NONE),
        if_then(
            Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(10)),
            &create_tokens_arriving(you(), &ANGEL, Amount::X, Arrival::NONE),
        ),
    ]))])
    .card()
    .creating(&[&SOLDIER, &ANGEL]);
