// Generated from the card store by `just card header`: notes go below the end marker.
//! Servant of the Stinger {1}{B}
//! Creature — Human Warlock, 1/3
//!
//! Deathtouch
//! Whenever this creature deals combat damage to a player, if you've committed a crime this turn,
//! you may sacrifice this creature. If you do, search your library for a card, put it into your
//! hand, then shuffle. (Targeting opponents, anything they control, and/or cards in their
//! graveyards is a crime.)
// End of the generated card header.
// Provisional (unread c8718b964ff3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ServantOfTheStinger
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::Crimes, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                may(you(), &sacrifice(this())),
                if_then(Condition::Did, &search(you(), Filter::Any, Found::ItToHand)),
            ])),
    ])
    .card();
