// Generated from the card store by `just card header`: notes go below the end marker.
//! Fatestitcher {3}{U}
//! Creature — Zombie Wizard, 1/2
//!
//! {T}: You may tap or untap another target permanent.
//! Unearth {U} ({U}: Return this card from your graveyard to the battlefield. It gains haste. Exile
//! it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a
//! sorcery.)
// End of the generated card header.
// Provisional (unread 08288bad7182, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fatestitcher
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
            .effect(&may(
                you(),
                &if_else(
                    Condition::Is(target(), Filter::Tapped),
                    &Effect::Untap(target()),
                    &Effect::Tap(target()),
                ),
            )),
        Ability::unearth(mana("{U}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
