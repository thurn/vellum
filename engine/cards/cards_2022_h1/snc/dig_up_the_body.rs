// Generated from the card store by `just card header`: notes go below the end marker.
//! Dig Up the Body {2}{B}
//! Instant
//!
//! Casualty 1 (As you cast this spell, you may sacrifice a creature with power 1 or greater. When
//! you do, copy this spell.)
//! Mill two cards, then you may return a creature card from your graveyard to your hand. (To mill a
//! card, put the top card of your library into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DigUpTheBody
    .abilities(&[Ability::spell().effect(&sequence(&[
        mill(you(), 2),
        sequence(&[
            may_choose(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .casting(&[CastingOption::Casualty(1)])
    .card();
