// Generated from the card store by `just card header`: notes go below the end marker.
//! Qarsi Revenant {1}{B}{B}
//! Creature — Vampire, 3/3
//!
//! Flying, deathtouch, lifelink
//! Renew — {2}{B}, Exile this card from your graveyard: Put a flying counter, a deathtouch counter,
//! and a lifelink counter on target creature. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QarsiRevenant
    .keywords(
        Keywords::DEATHTOUCH
            .union(Keywords::FLYING)
            .union(Keywords::LIFELINK),
    )
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .as_a_sorcery()
    .in_graveyard()
    .target(&TargetSpec::creature())
    .effect(&sequence(&[add_counter_kinds(
        target(),
        &[
            (CounterKind::Flying, 1),
            (CounterKind::Deathtouch, 1),
            (CounterKind::Lifelink, 1),
        ],
    )]))])
    .flavor_words(&[FlavorWord::new(0, "Renew")])
    .card();
