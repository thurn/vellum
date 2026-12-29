// Generated from the card store by `just card header`: notes go below the end marker.
//! Follow the Lumarets {1}{G}
//! Sorcery
//!
//! Infusion — Look at the top four cards of your library. You may reveal a creature or land card
//! from among them and put it into your hand. If you gained life this turn, you may instead reveal
//! two creature and/or land cards from among them and put them into your hand. Put the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_LAND: Filter =
    Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]);

pub static CARD: CardDef = Printed::FollowTheLumarets
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(
            Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        // Revealing one card is still allowed, by the sentence that this one would replace.
        &dig(
            you(),
            4,
            Taken::Choose(&Choose {
                count: 2,
                ..may_reveal_into_hand(CREATURE_OR_LAND)
            }),
            LibraryOrder::Random,
        ),
        &dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(CREATURE_OR_LAND)),
            LibraryOrder::Random,
        ),
    ))])
    .flavor_words(&[
        FlavorWord::new(0, "Infusion"),
        FlavorWord::instead_if(0, ""),
    ])
    .card();
