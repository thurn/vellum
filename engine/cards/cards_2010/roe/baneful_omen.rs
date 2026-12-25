// Generated from the card store by `just card header`: notes go below the end marker.
//! Baneful Omen {4}{B}{B}{B}
//! Enchantment
//!
//! At the beginning of your end step, you may reveal the top card of your library. If you do, each
//! opponent loses life equal to that card's mana value.
// End of the generated card header.
// Provisional (unread 53550840b558, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BanefulOmen
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may(you(), &reveal(top_of_library(&you(), 1))),
            if_then(
                Condition::Did,
                &Effect::LoseLife {
                    player: each_opponent(),
                    amount: Amount::ManaValue(those()),
                },
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
