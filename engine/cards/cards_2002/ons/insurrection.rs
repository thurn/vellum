// Generated from the card store by `just card header`: notes go below the end marker.
//! Insurrection {5}{R}{R}{R}
//! Sorcery
//!
//! Untap all creatures and gain control of them until end of turn. They gain haste until end of
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Insurrection
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Untap(permanents(Filter::Types(Types::CREATURE))),
        modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::Control],
            Duration::EndOfTurn,
        ),
        modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
