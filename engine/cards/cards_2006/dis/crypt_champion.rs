// Generated from the card store by `just card header`: notes go below the end marker.
//! Crypt Champion {3}{B}
//! Creature — Zombie, 2/2
//!
//! Double strike
//! When this creature enters, each player puts a creature card with mana value 3 or less from their
//! graveyard onto the battlefield.
//! When this creature enters, sacrifice it unless {R} was spent to cast it.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

const RETURN: Effect = sequence(&[
    for_each_player(
        each_player(),
        &Effect::ChooseCards {
            player: that_player(),
            among: cards_in(
                Zone::Graveyard,
                &that_player(),
                Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
            ),
            count: Amount::Fixed(1),
            limit: PickLimit::Exactly,
            prompt: Prompt::new(Purpose::Choose).places(Place::Battlefield, Place::None),
        },
    ),
    Effect::OwnersPut(&return_to_battlefield(those())),
]);

pub static CARD: CardDef = Printed::CryptChampion
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        when_enters(&RETURN),
        when_enters(&if_then(
            Condition::Not(&Condition::SpentMana(mana("{R}"))),
            &sacrifice(this()),
        )),
    ])
    .card();
