// Generated from the card store by `just card header`: notes go below the end marker.
//! Portal Mage {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! Flash
//! When this creature enters during the declare attackers step, you may reselect which player or
//! permanent target attacking creature is attacking. (It can't attack its controller or their
//! permanents.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PortalMage
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .triggers_while(&during(None, TurnPoint::Step(TurnStep::DeclareAttackers)))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Attacking]),
        ))
        .effect(&Effect::Keyword(&KeywordEffect::Combat(
            CombatEffect::ReselectAttackTarget {
                attackers: target(),
                optional: true,
            },
        )))])
    .card();
