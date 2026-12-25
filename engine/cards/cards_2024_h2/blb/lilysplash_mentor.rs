// Generated from the card store by `just card header`: notes go below the end marker.
//! Lilysplash Mentor {2}{G}{U}
//! Creature — Frog Druid, 4/4
//!
//! Reach
//! {1}{G}{U}: Exile another target creature you control, then return it to the battlefield under
//! its owner's control with a +1/+1 counter on it. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilysplashMentor
    .keywords(Keywords::REACH)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}{U}")))
        .as_a_sorcery()
        .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])).other())
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ]))])
    .card();
