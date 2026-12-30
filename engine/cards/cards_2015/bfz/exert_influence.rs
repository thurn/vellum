// Generated from the card store by `just card header`: notes go below the end marker.
//! Exert Influence {4}{U}
//! Sorcery
//!
//! Converge — Gain control of target creature if its power is less than or equal to the number of
//! colors of mana spent to cast this spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExertInfluence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_then(
            Condition::Compare(
                Amount::Power(target()),
                Comparison::AtMost,
                Amount::Paid(PaidAmount::ColorsSpent),
            ),
            &modify(target(), &[Modification::Control], Duration::Indefinite),
        ))])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();
