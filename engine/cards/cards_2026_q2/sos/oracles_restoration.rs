// Generated from the card store by `just card header`: notes go below the end marker.
//! Oracle's Restoration {G}
//! Sorcery
//!
//! Target creature you control gets +1/+1 until end of turn. You draw a card and gain 1 life.
// End of the generated card header.
// Provisional (unread cb360b8f0d02, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OraclesRestoration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
            gain_life(you(), 1),
        ]))])
    .card();
