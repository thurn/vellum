// Generated from the card store by `just card header`: notes go below the end marker.
//! Mouth of the Storm {6}{U}
//! Creature — Elemental, 6/6
//!
//! Flying
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! When this creature enters, creatures your opponents control get -3/-0 until your next turn.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MouthOfTheStorm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-3, 0)],
            Duration::UntilYourNextTurn,
        )),
    ])
    .card();
