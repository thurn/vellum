// Generated from the card store by `just card header`: notes go below the end marker.
//! Donna Noble {3}{R}
//! Legendary Creature — Human, 2/4
//!
//! Soulbond (You may pair this creature with another unpaired creature when either enters. They
//! remain paired for as long as you control both of them.)
//! Whenever Donna Noble or a creature it's paired with is dealt damage, Donna Noble deals that much
//! damage to target opponent.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::DonnaNoble
    .abilities(&[
        Ability::soulbond(),
        Ability::soulbond_other(),
        Ability::triggered(&Trigger::is_dealt_damage(Subject::THIS_OR_PARTNER, false))
            .target(&TargetSpec::opponent())
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Carried,
            }),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .card();
