// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercover Butler {2}{U/B}
//! Creature — Human Rogue, 2/3
//!
//! Whenever this creature attacks the player with the most life or tied for most life, it can't be
//! blocked this turn.
// End of the generated card header.
// Provisional (unread 8187f6390f61, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndercoverButler
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS.attacking(Players::MostLife)).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
