// Generated from the card store by `just card header`: notes go below the end marker.
//! Rabble Rousing {4}{W}
//! Enchantment
//!
//! Hideaway 5 (When this enchantment enters, look at the top five cards of your library, exile one
//! face down, then put the rest on the bottom in a random order.)
//! Whenever you attack with one or more creatures, create that many 1/1 green and white Citizen
//! creature tokens. Then if you control ten or more creatures, you may play the exiled card without
//! paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CITIZEN: CardDef = Token::CitizenToken.card();

const TEN_CREATURES: Condition = Condition::Compare(
    Amount::Count(&permanents(creature_you_control())),
    Comparison::AtLeast,
    Amount::Fixed(10),
);

pub static CARD: CardDef = Printed::RabbleRousing
    .abilities(&[
        Ability::hideaway(5),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            creature(),
            Declared::ANY,
        ))
        .effect(&sequence(&[
            create_tokens_arriving(you(), &CITIZEN, carried(), Arrival::NONE),
            if_then(
                TEN_CREATURES,
                &may_play_free(you(), Objects::ExiledWithThis),
            ),
        ])),
    ])
    .card()
    .creating(&[&CITIZEN]);
