// Generated from the card store by `just card header`: notes go below the end marker.
//! Inaction Injunction {1}{U}
//! Sorcery
//!
//! Detain target creature an opponent controls. (Until your next turn, that creature can't attack
//! or block and its activated abilities can't be activated.)
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InactionInjunction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Detain(
                target(),
            ))),
            draw(you(), 1),
        ]))])
    .card();
