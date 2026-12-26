// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaito's Pursuit {2}{B}
//! Sorcery
//!
//! Target player discards two cards. Ninjas and Rogues you control gain menace until end of turn.
//! (They can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NINJAS_AND_ROGUES: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Ninja),
        Filter::Subtype(Subtype::Rogue),
    ]),
    yours(),
]);

pub static CARD: CardDef = Printed::KaitosPursuit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            discard(target_player(), 2),
            modify(
                permanents(NINJAS_AND_ROGUES),
                &[Modification::AddKeywords(Keywords::MENACE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
