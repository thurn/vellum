// Generated from the card store by `just card header`: notes go below the end marker.
//! Salt Vampire {1}{B}
//! Creature — Vampire Shapeshifter, 2/2
//!
//! Lifelink
//! When this creature enters, look at target opponent's hand. You may choose a nonland card from
//! it. If you do, that player exiles that card, then draws a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaltVampire
    .keywords(Keywords::LIFELINK)
    .abilities(&[when_enters(&sequence(&[
        look_at(you(), hand_of(&target_player())),
        may_choose(
            you(),
            cards_in(Zone::Hand, &target_player(), nonland()),
            Prompt::new(Purpose::Choose).most(1),
        ),
        if_then(
            if_you_do(),
            &sequence(&[exile(those()), draw(target_player(), 1)]),
        ),
    ]))
    .target(&TargetSpec::opponent())])
    .card();
