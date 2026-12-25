// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost-Lit Drifter {2}{U}
//! Creature — Spirit, 2/2
//!
//! Flying
//! {2}{U}: Another target creature gains flying until end of turn.
//! Channel — {X}{U}, Discard this card: X target creatures gain flying until end of turn.
// End of the generated card header.
// Provisional (unread 4726c5317e0d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostLitDrifter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{U}")))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::channel(mana("{X}{U}"))
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
