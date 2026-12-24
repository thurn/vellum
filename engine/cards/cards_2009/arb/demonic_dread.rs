// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Dread {1}{B}{R}
//! Sorcery
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! Target creature can't block this turn.
// End of the generated card header.
// Provisional (unread 725356261643, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonicDread
    .abilities(&[
        Ability::cascade(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
