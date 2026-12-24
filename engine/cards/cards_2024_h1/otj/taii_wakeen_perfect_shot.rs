// Generated from the card store by `just card header`: notes go below the end marker.
//! Taii Wakeen, Perfect Shot {R}{W}
//! Legendary Creature — Human Mercenary, 2/3
//!
//! Whenever a source you control deals noncombat damage to a creature equal to that creature's
//! toughness, draw a card.
//! {X}, {T}: If a source you control would deal noncombat damage to a permanent or player this
//! turn, it deals that much damage plus X instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::TaiiWakeenPerfectShot
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage_equal_to_toughness(
            Subject::A(yours()),
            &creature(),
        ))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP])).effect(
            &Effect::ReplaceDamage {
                matching: &DamageMatch {
                    source: yours(),
                    to: None,
                    combat: Some(false),
                },
                rewrite: Rewrite::PlusAmount(&Amount::X),
                duration: Duration::EndOfTurn,
            },
        ),
    ])
    .card();
