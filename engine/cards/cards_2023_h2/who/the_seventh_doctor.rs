// Generated from the card store by `just card header`: notes go below the end marker.
//! The Seventh Doctor {3}{W}{U}
//! Legendary Creature — Time Lord Doctor, 3/6
//!
//! Whenever The Seventh Doctor attacks, choose a card in your hand. Defending player guesses
//! whether that card's mana value is greater than the number of artifacts you control. If they
//! guessed wrong, you may cast it without paying its mana cost. If you don't cast a spell this way,
//! investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of artifacts you control".
static ARTIFACTS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    yours(),
])));

pub static CARD: CardDef = Printed::TheSeventhDoctor
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        choose_hidden(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Any),
            Prompt::new(Purpose::Choose).most(1),
        ),
        guess_mana_value_above(Players::DefendingPlayer, &ARTIFACTS),
        if_then(Condition::Did, &may_cast_free(you(), those())),
        if_then(
            Condition::Not(&Condition::Did),
            &crate::tokens::investigate(),
        ),
    ]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
