// Generated from the card store by `just card header`: notes go below the end marker.
//! Force Away {1}{U}
//! Instant
//!
//! Return target creature to its owner's hand.
//! Ferocious — If you control a creature with power 4 or greater, you may draw a card. If you do,
//! discard a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForceAway
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(4),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &may(you(), &draw(you(), 1)),
            ),
            if_then(Condition::Did, &discard(you(), 1)),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .flavor_words(&[FlavorWord::last(0, "Ferocious")])
    .card();
