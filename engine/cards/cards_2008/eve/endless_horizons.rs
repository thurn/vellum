// Generated from the card store by `just card header`: notes go below the end marker.
//! Endless Horizons {3}{W}
//! Enchantment
//!
//! When this enchantment enters, search your library for any number of Plains cards, exile them,
//! then shuffle.
//! At the beginning of your upkeep, you may put a card you own exiled with this enchantment into
//! your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SEARCH: Effect = Effect::Search {
    player: Players::You,
    filter: Filter::Subtype(Subtype::Plains),
    count: Amount::Fixed(u8::MAX),
    found: Found::ExileWithThis,
};

pub static CARD: CardDef = Printed::EndlessHorizons
    .abilities(&[
        when_enters(&SEARCH),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_choose(
                you(),
                Objects::Matching(&exiled_with_this(), Filter::Owned(&Players::You)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .card();
