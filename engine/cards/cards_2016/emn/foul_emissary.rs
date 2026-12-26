// Generated from the card store by `just card header`: notes go below the end marker.
//! Foul Emissary {2}{G}
//! Creature — Human Horror, 1/1
//!
//! When this creature enters, look at the top four cards of your library. You may reveal a creature
//! card from among them and put it into your hand. Put the rest on the bottom of your library in
//! any order.
//! When you sacrifice this creature while casting a spell with emerge, create a 3/2 colorless
//! Eldrazi Horror creature token.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::ReducingKeyword;

static ELDRAZI_HORROR: CardDef = Token::EldraziHorrorToken.card();

pub static CARD: CardDef = Printed::FoulEmissary
    .abilities(&[
        when_enters(&dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::CREATURE))),
            LibraryOrder::Any,
        )),
        Ability::triggered(&Trigger::sacrificed_while_casting(ReducingKeyword::Emerge))
            .effect(&create_tokens(you(), &ELDRAZI_HORROR, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card()
    .creating(&[&ELDRAZI_HORROR]);
