// Generated from the card store by `just card header`: notes go below the end marker.
//! Emry, Lurker of the Loch {2}{U}
//! Legendary Creature — Merfolk Wizard, 1/2
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! When Emry enters, mill four cards.
//! {T}: Choose target artifact card in your graveyard. You may cast that card this turn. (You still
//! pay its costs. Timing rules still apply.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::EmryLurkerOfTheLoch
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        when_enters(&mill(you(), 4)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])))
            .effect(&permit_cast(
                you(),
                target(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.worded_this_turn(),
            )),
    ])
    .card();
