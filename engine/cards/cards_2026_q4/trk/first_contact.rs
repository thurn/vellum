// Generated from the card store by `just card header`: notes go below the end marker.
//! First Contact {1}{G}
//! Instant
//!
//! Mill four cards. You may put a permanent card from among them into your hand. If this spell is
//! the first spell you've cast this game, you gain 2 life. (To mill four cards, put the top four
//! cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirstContact
    .abilities(&[Ability::spell().effect(&sequence(&[
        mill(you(), 4),
        may_choose(
            you(),
            Objects::Matching(&those(), Filter::Types(Types::PERMANENT)),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
        if_then(
            Condition::Compare(
                Amount::SpellsCastThisGame(you()),
                Comparison::Equal,
                Amount::Fixed(1),
            ),
            &gain_life(you(), 2),
        ),
    ]))])
    .card();
