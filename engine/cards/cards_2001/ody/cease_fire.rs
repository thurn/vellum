// Generated from the card store by `just card header`: notes go below the end marker.
//! Cease-Fire {2}{W}
//! Instant
//!
//! Target player can't cast creature spells this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread e0b66955fe6b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CeaseFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: target_player(),
                    what: Governed::CastSpells(creature()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
