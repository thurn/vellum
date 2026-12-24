// Generated from the card store by `just card header`: notes go below the end marker.
//! Enter the Enigma {U}
//! Sorcery
//!
//! Target creature can't be blocked this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread e6a93167e694, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnterTheEnigma
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
