// Generated from the card store by `just card header`: notes go below the end marker.
//! Blue Sun's Twilight {X}{U}{U}
//! Sorcery
//!
//! Gain control of target creature with mana value X or less. If X is 5 or more, create a token
//! that's a copy of that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlueSunsTwilight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            mana_value_at_most_x(),
        ])))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::Indefinite),
            if_then(
                Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(5)),
                &create_copy(you(), target()),
            ),
        ]))])
    .card();
