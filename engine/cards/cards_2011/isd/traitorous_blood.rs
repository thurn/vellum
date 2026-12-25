// Generated from the card store by `just card header`: notes go below the end marker.
//! Traitorous Blood {1}{R}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap it. It gains trample and haste until
//! end of turn.
// End of the generated card header.
// Provisional (unread 0ba5b0cfd21e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TraitorousBlood
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::TRAMPLE.union(Keywords::HASTE),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
