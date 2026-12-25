// Generated from the card store by `just card header`: notes go below the end marker.
//! Boiling Blood {2}{R}
//! Instant
//!
//! Target creature attacks this turn if able.
//! Draw a card.
// End of the generated card header.
// Provisional (unread a503114cc11e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoilingBlood
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::MustAttack(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
