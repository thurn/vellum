// Generated from the card store by `just card header`: notes go below the end marker.
//! Multiple Choice {X}{U}
//! Sorcery
//!
//! If X is 1, scry 1, then draw a card.
//! If X is 2, you may choose a player. They return a creature they control to its owner's hand.
//! If X is 3, create a 4/4 blue and red Elemental creature token.
//! If X is 4 or more, do all of the above.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ALL: Condition = Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(4));
const ONE: Condition = Condition::Compare(Amount::X, Comparison::Equal, Amount::Fixed(1));
const TWO: Condition = Condition::Compare(Amount::X, Comparison::Equal, Amount::Fixed(2));
const THREE: Condition = Condition::Compare(Amount::X, Comparison::Equal, Amount::Fixed(3));

static ELEMENTAL: CardDef = Token::ElementalToken.card();

pub static CARD: CardDef = Printed::MultipleChoice
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_then(
            Condition::Any(&[ONE, ALL]),
            &sequence(&[scry(you(), 1), draw(you(), 1)]),
        ),
        if_then(
            Condition::Any(&[TWO, ALL]),
            &may(
                you(),
                &sequence(&[
                    choose_value(you(), ChosenKind::Player),
                    choose(
                        Players::Chosen,
                        permanents_controlled_by(&Players::Chosen, creature()),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    return_to_hand(those()),
                ]),
            ),
        ),
        if_then(
            Condition::Any(&[THREE, ALL]),
            &create_tokens(you(), &ELEMENTAL, 1),
        ),
    ]))])
    .card()
    .creating(&[&ELEMENTAL]);
