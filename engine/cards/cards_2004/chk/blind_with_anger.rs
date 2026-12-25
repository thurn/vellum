// Generated from the card store by `just card header`: notes go below the end marker.
//! Blind with Anger {3}{R}
//! Instant — Arcane
//!
//! Untap target nonlegendary creature and gain control of it until end of turn. That creature gains
//! haste until end of turn.
// End of the generated card header.
// Provisional (unread 646e0435bae0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindWithAnger
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And]).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();
