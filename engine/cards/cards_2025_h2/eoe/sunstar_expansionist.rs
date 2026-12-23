// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunstar Expansionist {1}{W}
//! Creature — Human Knight, 2/3
//!
//! When this creature enters, if an opponent controls more lands than you, create a Lander token.
//! (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land
//! card, put it onto the battlefield tapped, then shuffle.")
//! Landfall — Whenever a land you control enters, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::LANDER;

const YOUR_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));

pub static CARD: CardDef = Printed::SunstarExpansionist
    .abilities(&[
        when_enters(&create_tokens(you(), &LANDER, 1)).only_if(&Condition::Compare(
            Amount::Most(each_opponent(), &YOUR_LANDS),
            Comparison::MoreThan,
            YOUR_LANDS,
        )),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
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
