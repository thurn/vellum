// Generated from the card store by `just card header`: notes go below the end marker.
//! Appa, Loyal Sky Bison {4}{W}{W}
//! Legendary Creature — Bison Ally, 4/4
//!
//! Flying
//! Whenever Appa enters or attacks, choose one —
//! • Target creature you control gains flying until end of turn.
//! • Airbend another target nonland permanent you control. (Exile it. While it's exiled, its owner
//! may cast it for {2} rather than its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(
        &modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ),
        &[TargetSpec::permanent(creature_you_control())],
    ),
    Mode::new(
        &airbend(target()),
        &[TargetSpec::permanent(Filter::All(&[nonland(), yours()])).other()],
    ),
]);

pub static CARD: CardDef = Printed::AppaLoyalSkyBison
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&MODAL),
        Ability::triggered(&Trigger::ATTACKS)
            .choosing(&MODAL)
            .in_paragraph_before(),
    ])
    .card();
