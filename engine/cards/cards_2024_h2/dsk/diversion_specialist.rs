// Generated from the card store by `just card header`: notes go below the end marker.
//! Diversion Specialist {3}{R}
//! Creature — Human Warrior, 4/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! {1}, Sacrifice another creature or enchantment: Exile the top card of your library. You may play
//! it this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiversionSpecialist
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ENCHANTMENT),
        ]))],
    ))
    .effect(&sequence(&[
        exile(top_of_library(&you(), 1)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.played().worded_this_turn(),
        ),
    ]))])
    .card();
