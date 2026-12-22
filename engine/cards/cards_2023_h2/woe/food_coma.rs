// Generated from the card store by `just card header`: notes go below the end marker.
//! Food Coma {3}{W}
//! Enchantment
//!
//! When this enchantment enters, exile target creature an opponent controls until this enchantment
//! leaves the battlefield. Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
// End of the generated card header.
// Phase draft 67b1c3445ac5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::FoodComa
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            exile_until_this_leaves(target()),
            create_tokens(you(), &FOOD, 1),
        ]))])
    .card()
    .creating(&[&FOOD]);
