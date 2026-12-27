// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonhold {2}{R/W}
//! Instant
//!
//! Target player can't play lands this turn if {R} was spent to cast this spell and can't cast
//! creature spells this turn if {W} was spent to cast this spell. (Do both if {R}{W} was spent.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Moonhold
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            if_then(
                Condition::SpentMana(mana("{R}")),
                &change_rule(
                    &RuleChange {
                        players: target_player(),
                        what: Governed::PlayLands,
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ),
            if_then(
                Condition::SpentMana(mana("{W}")),
                &change_rule(
                    &RuleChange {
                        players: target_player(),
                        what: Governed::CastSpells(creature()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();
