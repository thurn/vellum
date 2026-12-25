// Generated from the card store by `just card header`: notes go below the end marker.
//! Acclaimed Contender {2}{W}
//! Creature — Human Knight, 3/3
//!
//! When this creature enters, if you control another Knight, look at the top five cards of your
//! library. You may reveal a Knight, Aura, Equipment, or legendary artifact card from among them
//! and put it into your hand. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (unread 8ebb09664842, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcclaimedContender
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Knight),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&dig(
            you(),
            5,
            Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
                Filter::Subtype(Subtype::Knight),
                Filter::Subtype(Subtype::Aura),
                Filter::Subtype(Subtype::Equipment),
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ]))),
            LibraryOrder::Random,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
