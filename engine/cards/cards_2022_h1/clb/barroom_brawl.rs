// Generated from the card store by `just card header`: notes go below the end marker.
//! Barroom Brawl {1}{G}
//! Sorcery
//!
//! Target creature you control fights target creature the opponent to your left controls. Then that
//! player may copy this spell and may choose new targets for the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The opponent to your left".
const LEFT: Players = Players::NextSeated(&Players::You, true);

pub static CARD: CardDef = Printed::BarroomBrawl
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[creature(), Filter::Whose(&LEFT)])),
        ])
        .effect(&sequence(&[
            fight(target(), nth_target(1)),
            may(LEFT, &copy_spell_for(LEFT, Objects::This)),
        ]))])
    .card();
