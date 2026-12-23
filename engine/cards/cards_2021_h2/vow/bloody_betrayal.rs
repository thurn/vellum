// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloody Betrayal {2}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn. Create a Blood token. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this
//! token: Draw a card.")
// End of the generated card header.
// Phase draft effcfa90de6d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::BloodyBetrayal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            create_tokens(you(), &BLOOD, 1),
        ]))])
    .card()
    .creating(&[&BLOOD]);
