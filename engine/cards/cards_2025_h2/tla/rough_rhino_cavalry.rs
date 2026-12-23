// Generated from the card store by `just card header`: notes go below the end marker.
//! Rough Rhino Cavalry {4}{R}
//! Creature — Human Mercenary, 5/5
//!
//! Firebending 2 (Whenever this creature attacks, add {R}{R}. This mana lasts until end of combat.)
//! Exhaust — {8}: Put two +1/+1 counters on this creature. It gains trample until end of turn.
//! (Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoughRhinoCavalry
    .abilities(&[
        firebending(2),
        Ability::activated(Cost::mana(mana("{8}")))
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 2),
                modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
            ]))
            .exhaust(),
    ])
    .card();
