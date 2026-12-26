// Generated from the card store by `just card header`: notes go below the end marker.
//! Crush the Weak {2}{R}
//! Sorcery
//!
//! Crush the Weak deals 2 damage to each creature. If a creature dealt damage this way would die
//! this turn, exile it instead.
//! Foretell {R} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EACH_CREATURE: Objects = permanents(Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::CrushTheWeak
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(EACH_CREATURE),
                amount: Amount::Fixed(2),
            },
            exile_instead_if_dies_this_turn(those()),
        ])),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{R}"))])
    .card();
