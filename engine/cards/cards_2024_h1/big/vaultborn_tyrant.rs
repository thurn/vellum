// Generated from the card store by `just card header`: notes go below the end marker.
//! Vaultborn Tyrant {5}{G}{G}
//! Creature — Dinosaur, 6/6
//!
//! Trample
//! Whenever this creature or another creature you control with power 4 or greater enters, you gain
//! 3 life and draw a card.
//! When this creature dies, if it's not a token, create a token that's a copy of it, except it's an
//! artifact in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BIG_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[creature(), yours(), power_at_least(4)])),
);

pub static CARD: CardDef = Printed::VaultbornTyrant
    .keywords(Keywords::TRAMPLE)
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(Types::ARTIFACT)])])
    .abilities(&[
        Ability::triggered(&BIG_ENTERS)
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[gain_life(you(), 3), draw(you(), 1)])),
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::Not(&Condition::Token(this())))
            .effect(&create_copy_except(you(), this(), ExceptIx::new(0))),
    ])
    .card();
