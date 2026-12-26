// Generated from the card store by `just card header`: notes go below the end marker.
//! Role Reversal {U}{U}{R}
//! Sorcery
//!
//! Exchange control of two target permanents that share a permanent type.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoleReversal
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::exactly(2, TargetKind::Permanent, Filter::Any)
                .sharing(Quality::PermanentType),
        )
        .effect(&exchange_control(target(), target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ROLE: &str = Card::RoleReversal;
    const DJINN: &str = Card::MahamotiDjinn;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Role Reversal exchanges control of two creatures")
                .interaction(&[DJINN])
                .battlefield(
                    P0,
                    &[Card::Island, Card::Island, Card::Mountain, Prop::Vanilla],
                )
                .hand(P0, &[ROLE])
                .battlefield(P1, &[DJINN])
                .actions(&[
                    ME.casts(ROLE),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.controls(DJINN, 1),
                    THEM.controls(Prop::Vanilla, 1),
                ]),
        ];
}
