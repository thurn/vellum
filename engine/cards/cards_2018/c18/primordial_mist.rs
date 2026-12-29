// Generated from the card store by `just card header`: notes go below the end marker.
//! Primordial Mist {4}{U}
//! Enchantment
//!
//! At the beginning of your end step, you may manifest the top card of your library. (Put it onto
//! the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's
//! a creature card.)
//! Exile a face-down permanent you control face up: You may play that card this turn. (You still
//! pay its costs. Timing rules still apply.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimordialMist
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&may(you(), &Effect::manifest_top(&Players::You, 1))),
        Ability::activated(Cost::of_parts(&[CostPart::exile(
            1,
            Zone::Battlefield,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
                Filter::FaceDown,
            ]),
        )]))
        .effect(&permit_cast(
            you(),
            Objects::Paid(CostAction::Exile),
            Duration::EndOfTurn,
            CastTerms::PLAIN.played().worded_this_turn(),
        )),
    ])
    .card();
