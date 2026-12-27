// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of Bolas {3}{B}
//! Creature — Human Wizard, 2/1
//!
//! When this creature enters, sacrifice another creature. You gain X life and draw X cards, where X
//! is that creature's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscipleOfBolas
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&sequence(&[
            sacrifice_another(you(), Filter::Types(Types::CREATURE)),
            Effect::GainLife {
                player: you(),
                amount: Amount::Power(Objects::Sacrificed),
            },
            Effect::Draw {
                player: you(),
                count: Amount::Power(Objects::Sacrificed),
            },
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And])
        .refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
