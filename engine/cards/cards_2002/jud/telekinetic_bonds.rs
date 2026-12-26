// Generated from the card store by `just card header`: notes go below the end marker.
//! Telekinetic Bonds {2}{U}{U}{U}
//! Enchantment
//!
//! Whenever a player discards a card, you may pay {1}{U}. If you do, you may tap or untap target
//! permanent.
// End of the generated card header.
// Provisional (unread e2a858302597, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TelekineticBonds
    .abilities(
        &[Ability::triggered(&Trigger::discards(Players::EachPlayer))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&sequence(&[
                may_pay(you(), mana("{1}{U}")),
                if_then(
                    if_you_do(),
                    &may(
                        you(),
                        &if_else(
                            Condition::Is(target(), Filter::Tapped),
                            &Effect::Untap(target()),
                            &Effect::Tap(target()),
                        ),
                    ),
                ),
            ]))],
    )
    .card();
