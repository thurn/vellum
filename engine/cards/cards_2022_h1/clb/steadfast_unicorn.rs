// Generated from the card store by `just card header`: notes go below the end marker.
//! Steadfast Unicorn {W}
//! Creature — Unicorn, 1/2
//!
//! {3}{W}: Creatures you control get +1/+1 and gain vigilance until end of turn. Activate only
//! during your turn. (Attacking doesn't cause them to tap.)
// End of the generated card header.
// Phase draft bfd7d7a59573: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteadfastUnicorn
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{W}")))
        .during_your_turn()
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
