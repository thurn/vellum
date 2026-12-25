// Generated from the card store by `just card header`: notes go below the end marker.
//! Orim's Chant {W}
//! Instant
//!
//! Kicker {W} (You may pay an additional {W} as you cast this spell.)
//! Target player can't cast spells this turn. If this spell was kicked, creatures can't attack this
//! turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target player can't cast spells this turn."
const SILENCED: RuleChange = RuleChange {
    players: target_player(),
    what: Governed::CastSpells(Filter::Any),
    when: When::Never,
};

/// "Creatures can't attack this turn."
const NO_ATTACKS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Attack {
        attackers: permanents(creature()),
        unless_defender_controls: None,
    },
    when: When::Never,
};

pub static CARD: CardDef = Printed::OrimsChant
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            change_rule(&SILENCED, Duration::EndOfTurn),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &change_rule(&NO_ATTACKS, Duration::EndOfTurn),
            ),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
