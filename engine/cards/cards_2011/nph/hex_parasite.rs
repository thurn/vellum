// Generated from the card store by `just card header`: notes go below the end marker.
//! Hex Parasite {1}
//! Artifact Creature — Phyrexian Insect, 1/1
//!
//! {X}{B/P}: Remove up to X counters from target permanent. For each counter removed this way, this
//! creature gets +1/+0 until end of turn. ({B/P} can be paid with either {B} or 2 life.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HexParasite
    .abilities(&[Ability::activated(Cost::mana(mana("{X}{B/P}")))
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&sequence(&[
            Effect::RemoveCounters {
                objects: target(),
                kind: None,
                count: Amount::X,
                up_to: true,
            },
            modify(
                this(),
                &[Modification::plus_pt_by(&Amount::ThatMany, &Amount::Fixed(0))],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
