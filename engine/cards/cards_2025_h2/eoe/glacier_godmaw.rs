// Generated from the card store by `just card header`: notes go below the end marker.
//! Glacier Godmaw {5}{G}{G}
//! Creature — Leviathan, 6/6
//!
//! Trample
//! When this creature enters, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice
//! this token: Search your library for a basic land card, put it onto the battlefield tapped, then
//! shuffle.")
//! Landfall — Whenever a land you control enters, creatures you control get +1/+1 and gain
//! vigilance and haste until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::GlacierGodmaw
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&create_tokens(you(), &LANDER, 1)),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .effect(&modify(
            permanents(Filter::All(&[creature(), yours()])),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::HASTE)),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&LANDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
