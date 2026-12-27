// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Meditation {3}{U}
//! Sorcery
//!
//! Draw three cards. Then discard two cards unless you discard a creature card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticMeditation
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        unless(
            &discard(you(), 2),
            you(),
            Cost::part(&CostPart::discard(Filter::Types(Types::CREATURE))),
        ),
    ]))])
    .card();
