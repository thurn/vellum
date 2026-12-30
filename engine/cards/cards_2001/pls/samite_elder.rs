// Generated from the card store by `just card header`: notes go below the end marker.
//! Samite Elder {2}{W}
//! Creature — Human Cleric, 1/2
//!
//! {T}: Choose target permanent you control. Creatures you control gain protection from each of
//! that permanent's colors until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT: Objects = target();

pub static CARD: CardDef = Printed::SamiteElder
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::permanent(Filter::Whose(&Players::You)))
        .effect(&modify(
            permanents(Filter::All(&[creature(), yours()])),
            &[Modification::AddProtection(Protection::ColorsOf(&THAT))],
            Duration::EndOfTurn,
        ))])
    .card();
