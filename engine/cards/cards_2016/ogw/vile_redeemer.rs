// Generated from the card store by `just card header`: notes go below the end marker.
//! Vile Redeemer {2}{G}
//! Creature — Eldrazi, 3/3
//!
//! Devoid (This card has no color.)
//! Flash
//! When you cast this spell, you may pay {C}. If you do, create a 1/1 colorless Eldrazi Scion
//! creature token for each nontoken creature that died under your control this turn. Those tokens
//! have "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::VileRedeemer
    .keywords(Keywords::DEVOID.union(Keywords::FLASH))
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .effect(&sequence(&[
            may_pay(you(), mana("{C}")),
            if_then(
                if_you_do(),
                &create_tokens_arriving(
                    you(),
                    &ELDRAZI_SCION,
                    Amount::Tally(
                        Players::You,
                        Tally::ZoneMoves(ZoneMoves::died(&Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Not(&Filter::Token),
                        ]))),
                        Span::ThisTurn,
                    ),
                    Arrival::NONE,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Token))])])
    .card()
    .creating(&[&ELDRAZI_SCION]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
