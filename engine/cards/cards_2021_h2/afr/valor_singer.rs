// Generated from the card store by `just card header`: notes go below the end marker.
//! Valor Singer {2}{R}
//! Creature — Tiefling Bard, 2/3
//!
//! Combat Inspiration — At the beginning of combat on your turn, target creature you control gets
//! +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread fefa4058fe77, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValorSinger
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Combat Inspiration")])
    .card();
