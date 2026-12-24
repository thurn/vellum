// Generated from the card store by `just card header`: notes go below the end marker.
//! Zoanthrope {X}{U}{R}
//! Creature — Tyranid, 0/0
//!
//! Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when
//! it enters.)
//! Flying, ward {2}
//! Warp Blast — When this creature enters, it deals X damage to any target.
// End of the generated card header.
// Provisional (unread 0401fda445a4, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Zoanthrope
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::RAVENOUS[0],
        Ability::RAVENOUS[1],
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            }),
    ])
    .flavor_words(&[FlavorWord::new(3, "Warp Blast")])
    .card();
