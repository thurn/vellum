// Generated from the card store by `just card header`: notes go below the end marker.
//! Truefire Captain {R}{R}{W}{W}
//! Creature — Human Knight, 4/3
//!
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
//! Whenever this creature is dealt damage, it deals that much damage to target player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TruefireCaptain
    .abilities(&[
        Ability::mentor(),
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
            .target(&TargetSpec::player())
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Carried,
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
