// Generated from the card store by `just card header`: notes go below the end marker.
//! Unwilling Recruit {X}{R}{R}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. It gets +X/+0 and gains
//! haste until end of turn.
// End of the generated card header.
// Provisional (unread e43fc83c2099, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnwillingRecruit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[
                    Modification::pt_by(&Amount::X, &Amount::Fixed(0), PtSigns::Plus),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
