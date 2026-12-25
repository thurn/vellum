// Generated from the card store by `just card header`: notes go below the end marker.
//! Lazav, Familiar Stranger {1}{U}{B}
//! Legendary Creature — Shapeshifter, 1/4
//!
//! Whenever you commit a crime, put a +1/+1 counter on Lazav. Then you may exile a card from a
//! graveyard. If a creature card was exiled this way, you may have Lazav become a copy of that card
//! until end of turn. This ability triggers only once each turn. (Targeting opponents, anything
//! they control, and/or cards in their graveyards is a crime.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANY_GRAVEYARD: Objects = Objects::CardsIn {
    players: &each_player(),
    zones: &[Zone::Graveyard],
};

pub static CARD: CardDef = Printed::LazavFamiliarStranger
    .abilities(&[Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            may_choose(you(), ANY_GRAVEYARD, Prompt::new(Purpose::Choose).most(1)),
            exile(those()),
            if_then(
                Condition::Is(those(), creature()),
                &may(you(), &become_copy(this(), those(), Duration::EndOfTurn)),
            ),
        ]))
        .triggers_once_each_turn()])
    .card();
