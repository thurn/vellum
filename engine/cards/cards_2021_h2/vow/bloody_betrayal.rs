// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloody Betrayal {2}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn. Create a Blood token. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this
//! token: Draw a card.")
// End of the generated card header.
// Provisional (unread effcfa90de6d, rulings, ui): `just set debt` says what is left to settle.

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
