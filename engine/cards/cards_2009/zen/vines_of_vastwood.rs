// Generated from the card store by `just card header`: notes go below the end marker.
//! Vines of Vastwood {G}
//! Instant
//!
//! Kicker {G} (You may pay an additional {G} as you cast this spell.)
//! Target creature can't be the target of spells or abilities your opponents control this turn. If
//! this spell was kicked, that creature gets +4/+4 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CANT_BE_TARGETED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CantBeTargetedByOpponents(target()),
    when: When::Never,
};

pub static CARD: CardDef = Printed::VinesOfVastwood
    .casting(&[CastingOption::Kicker {
        cost: mana("{G}"),
        min_x: 0,
        parts: &[],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            change_rule(&CANT_BE_TARGETED, Duration::EndOfTurn),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &modify(
                    target(),
                    &[Modification::ModifyPt(4, 4)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
