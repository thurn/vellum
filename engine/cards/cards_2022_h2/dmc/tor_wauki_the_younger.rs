// Generated from the card store by `just card header`: notes go below the end marker.
//! Tor Wauki the Younger {3}{B}{R}
//! Legendary Creature — Human Archer, 3/3
//!
//! Reach, lifelink
//! If another source you control would deal noncombat damage to a permanent or player, it deals
//! that much damage plus 1 to that permanent or player instead.
//! Whenever you cast an instant or sorcery spell, Tor Wauki deals 2 damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TorWaukiTheYounger
    .keywords(Keywords::LIFELINK.union(Keywords::REACH))
    .abilities(&[
        Ability::replacing(&damage_plus(
            &DamageMatch {
                source: Filter::All(&[yours(), Filter::Not(&Filter::OneOf(&Objects::This))]),
                to: None,
                combat: Some(false),
            },
            1,
        )),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
