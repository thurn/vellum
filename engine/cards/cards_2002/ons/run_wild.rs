// Generated from the card store by `just card header`: notes go below the end marker.
//! Run Wild {G}
//! Instant
//!
//! Until end of turn, target creature gains trample and "{G}: Regenerate this creature."
// End of the generated card header.
// Provisional (unread a17bb0754aba, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunWild
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        ))])
    .grants(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
