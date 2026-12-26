// Generated from the card store by `just card header`: notes go below the end marker.
//! Endling {2}{B}{B}
//! Creature — Zombie Shapeshifter, 3/3
//!
//! {B}: This creature gains menace until end of turn.
//! {B}: This creature gains deathtouch until end of turn.
//! {B}: This creature gains undying until end of turn. (When this creature dies, if it had no +1/+1
//! counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on
//! it.)
//! {1}: This creature gets +1/-1 or -1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Endling
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(ManaCost::generic(1))).effect(&one_of(&[
            modify(
                this(),
                &[Modification::ModifyPt(1, -1)],
                Duration::EndOfTurn,
            ),
            modify(
                this(),
                &[Modification::ModifyPt(-1, 1)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .grants(&[Ability::undying()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
