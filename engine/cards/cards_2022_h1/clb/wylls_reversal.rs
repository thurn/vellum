// Generated from the card store by `just card header`: notes go below the end marker.
//! Wyll's Reversal {2}{R}
//! Instant
//!
//! Choose target spell or ability with one or more targets. Roll a d20 and add the greatest power
//! among creatures you control.
//! 1—14 | You may choose new targets for that spell or ability.
//! 15+ | You may choose new targets for that spell or ability. Then copy it. You may choose new
//! targets for the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may choose new targets for that spell or ability."
const NEW_TARGETS: Effect = Effect::OnStack(StackEffect::ChangeTargets {
    of: target(),
    how: TargetChange::ChooseNew,
});

pub static CARD: CardDef = Printed::WyllsReversal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell_or_ability().with_one_or_more_targets())
        .effect(&Effect::roll_d_plus(
            20,
            Amount::Greatest(Stat::Power, &permanents(creature_you_control())),
            &[Effect::result_table(&[
                row(1, 14, &[NEW_TARGETS]),
                row_up(15, &[NEW_TARGETS, copy_spell(target())]),
            ])],
        ))])
    .card();
