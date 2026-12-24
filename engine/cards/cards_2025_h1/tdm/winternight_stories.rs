// Generated from the card store by `just card header`: notes go below the end marker.
//! Winternight Stories {2}{U}
//! Sorcery
//!
//! Draw three cards. Then discard two cards unless you discard a creature card.
//! Harmonize {4}{U} (You may cast this card from your graveyard for its harmonize cost. You may tap
//! a creature you control to reduce that cost by {X}, where X is its power. Then exile this spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WinternightStories
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        unless(
            &discard(you(), 2),
            you(),
            Cost::part(&CostPart::discard(Filter::Types(Types::CREATURE))),
        ),
    ]))])
    .casting(&[CastingOption::harmonize(mana("{4}{U}"))])
    .card();
