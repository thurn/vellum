// Generated from the card store by `just card header`: notes go below the end marker.
//! Sibling Rivalry {3}{R}
//! Sorcery
//!
//! Gain control of target artifact or creature until end of turn. Untap it. It gains haste until
//! end of turn. Create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana
//! can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Provisional (unread b175d3eaf319, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::SiblingRivalry
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            create_tapped_tokens(you(), &POWERSTONE, 1),
        ]))])
    .card()
    .creating(&[&POWERSTONE]);
