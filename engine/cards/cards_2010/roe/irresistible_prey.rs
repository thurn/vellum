// Generated from the card store by `just card header`: notes go below the end marker.
//! Irresistible Prey {G}
//! Sorcery
//!
//! Target creature must be blocked this turn if able.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 671ed7ef7897, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrresistiblePrey
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::MustBeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
