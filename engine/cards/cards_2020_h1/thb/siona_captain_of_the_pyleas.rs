// Generated from the card store by `just card header`: notes go below the end marker.
//! Siona, Captain of the Pyleas {1}{G}{W}
//! Legendary Creature — Human Soldier, 2/2
//!
//! When Siona enters, look at the top seven cards of your library. You may reveal an Aura card from
//! among them and put it into your hand. Put the rest on the bottom of your library in a random
//! order.
//! Whenever an Aura you control becomes attached to a creature you control, create a 1/1 white
//! Human Soldier creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::SionaCaptainOfThePyleas
    .abilities(&[
        when_enters(&dig(
            you(),
            7,
            Taken::Choose(&may_reveal_into_hand(Filter::Subtype(Subtype::Aura))),
            LibraryOrder::Random,
        )),
        Ability::triggered(&Trigger::becomes_attached(
            vellum_card::Subject::A(Filter::All(&[Filter::Subtype(Subtype::Aura), yours()])),
            &Filter::All(&[creature(), yours()]),
        ))
        .effect(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
