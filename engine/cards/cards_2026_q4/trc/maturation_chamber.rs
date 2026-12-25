// Generated from the card store by `just card header`: notes go below the end marker.
//! Maturation Chamber {1}{W}
//! Artifact
//!
//! Whenever you cast an artifact spell, put a charge counter on this artifact.
//! {4}, {T}: Create a 1/1 colorless Borg artifact creature token for each charge counter on this
//! artifact. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 709633bb9250, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Maturation Chamber
static BORG: CardDef = Token::BorgToken.card();

pub static CARD: CardDef = Printed::MaturationChamber
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .effect(&create_tokens_arriving(
                you(),
                &BORG,
                Amount::Counters(Objects::This, CounterKind::Charge),
                Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&BORG]);
