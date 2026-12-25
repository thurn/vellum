// Generated from the card store by `just card header`: notes go below the end marker.
//! Champion of Wits {2}{U}
//! Creature — Snake Wizard, 2/1
//!
//! When this creature enters, you may draw cards equal to its power. If you do, discard two cards.
//! Eternalize {5}{U}{U} ({5}{U}{U}, Exile this card from your graveyard: Create a token that's a
//! copy of it, except it's a 4/4 black Zombie Snake Wizard with no mana cost. Eternalize only as a
//! sorcery.)
// End of the generated card header.
// Provisional (unread 27e979705a9e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChampionOfWits
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &Effect::Draw {
                    player: you(),
                    count: Amount::Power(Objects::This),
                },
            ),
            if_then(Condition::Did, &discard(you(), 2)),
        ])),
        Ability::eternalize(mana("{5}{U}{U}"), 0),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .excepts(&[ETERNALIZED])
    .card();
