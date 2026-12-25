// Generated from the card store by `just card header`: notes go below the end marker.
//! Mark of Mutiny {2}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Put a +1/+1 counter on it and untap it. That
//! creature gains haste until end of turn. (It can attack and {T} this turn.)
// End of the generated card header.
// Provisional (unread 3e2ca12fd829, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarkOfMutiny
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            add_counters(target(), CounterKind::PlusOne, 1),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And]).refers(&[
        (0, Reference::It),
        (2, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();
