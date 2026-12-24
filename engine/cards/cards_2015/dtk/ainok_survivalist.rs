// Generated from the card store by `just card header`: notes go below the end marker.
//! Ainok Survivalist {1}{G}
//! Creature — Dog Shaman, 2/1
//!
//! Megamorph {1}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
//! When this creature is turned face up, destroy target artifact or enchantment an opponent
//! controls.
// End of the generated card header.
// Provisional (unread 9cf8c5fb02fb, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AinokSurvivalist
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ]),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{1}{G}")))])
    .card();
