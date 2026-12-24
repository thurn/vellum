// Generated from the card store by `just card header`: notes go below the end marker.
//! Decree of Justice {X}{X}{2}{W}{W}
//! Sorcery
//!
//! Create X 4/4 white Angel creature tokens with flying.
//! Cycling {2}{W} ({2}{W}, Discard this card: Draw a card.)
//! When you cycle this card, you may pay {X}. If you do, create X 1/1 white Soldier creature
//! tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Decree of Justice
static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::DecreeOfJustice
    .abilities(&[
        Ability::spell().effect(&create_tokens_arriving(
            you(),
            &ANGEL,
            Amount::X,
            Arrival::NONE,
        )),
        Ability::cycling(mana("{2}{W}")),
        Ability::triggered(&Trigger::CYCLED).effect(&sequence(&[
            may_pay(you(), mana("{X}")),
            if_then(
                if_you_do(),
                &create_tokens_arriving(you(), &SOLDIER, Amount::ThatMany, Arrival::NONE),
            ),
        ])),
    ])
    .card()
    .creating(&[&ANGEL, &SOLDIER]);
