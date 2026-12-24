// Generated from the card store by `just card header`: notes go below the end marker.
//! Overlord of the Boilerbilges {4}{R}{R}
//! Enchantment Creature — Avatar Horror, 5/5
//!
//! Impending 4—{2}{R}{R} (If you cast this spell for its impending cost, it enters with four time
//! counters and isn't a creature until the last is removed. At the beginning of your end step,
//! remove a time counter from it.)
//! Whenever this permanent enters or attacks, it deals 4 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EFFECT: Effect = deal_damage_to_any_target(4);

pub static CARD: CardDef = Printed::OverlordOfTheBoilerbilges
    .abilities(&[
        Ability::impending(),
        Ability::impending_countdown(),
        when_enters(&EFFECT).target(&TargetSpec::any_target()),
        whenever_attacks(&EFFECT)
            .target(&TargetSpec::any_target())
            .in_paragraph_before(),
    ])
    .casting(&[CastingOption::Impending {
        cost: mana("{2}{R}{R}"),
        counters: 4,
    }])
    .card();
