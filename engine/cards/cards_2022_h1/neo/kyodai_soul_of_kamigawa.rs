// Generated from the card store by `just card header`: notes go below the end marker.
//! Kyodai, Soul of Kamigawa {3}{W}
//! Legendary Creature — Dragon Spirit, 3/3
//!
//! Flash
//! Flying
//! When Kyodai enters, another target permanent gains indestructible for as long as you control
//! Kyodai.
//! {W}{U}{B}{R}{G}: Kyodai gets +5/+5 until end of turn.
// End of the generated card header.
// Provisional (unread 8862cfc7e709, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KyodaiSoulOfKamigawa
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            )),
        Ability::activated(Cost::mana(mana("{W}{U}{B}{R}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(5, 5)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
