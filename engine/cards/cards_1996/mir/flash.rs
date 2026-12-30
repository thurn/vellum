// Generated from the card store by `just card header`: notes go below the end marker.
//! Flash {1}{U}
//! Instant
//!
//! You may put a creature card from your hand onto the battlefield. If you do, sacrifice it unless
//! you pay its mana cost reduced by {2}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flash
    .abilities(&[Ability::spell().effect(&sequence(&[
        may_choose_hidden(
            you(),
            cards_in(Zone::Hand, &you(), creature()),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&onto_battlefield(those())),
        Effect::Choice(ChoiceEffect::PayItsReducedManaCostOrSacrifice {
            of: those(),
            less: 2,
        }),
    ]))])
    .card();
