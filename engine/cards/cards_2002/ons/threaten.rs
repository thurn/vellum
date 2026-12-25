// Generated from the card store by `just card header`: notes go below the end marker.
//! Threaten {2}{R}
//! Sorcery
//!
//! Untap target creature and gain control of it until end of turn. That creature gains haste until
//! end of turn. (It can attack and {T} this turn.)
// End of the generated card header.
// Provisional (unread ea2ac31c95ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Threaten
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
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
