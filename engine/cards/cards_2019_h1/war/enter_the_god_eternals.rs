// Generated from the card store by `just card header`: notes go below the end marker.
//! Enter the God-Eternals {2}{U}{U}{B}
//! Sorcery
//!
//! Enter the God-Eternals deals 4 damage to target creature and you gain life equal to the damage
//! dealt this way. Target player mills four cards. Amass Zombies 4. (Put four +1/+1 counters on an
//! Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie
//! Army creature token first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnterTheGodEternals
    .abilities(&[Ability::spell()
        .recipient_first()
        .targeting(&[TargetSpec::creature(), TargetSpec::player()])
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
            mill(nth_target_player(1), 4),
            amass(crate::tokens::ZOMBIES, 4),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::Stop, Join::Stop])])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
