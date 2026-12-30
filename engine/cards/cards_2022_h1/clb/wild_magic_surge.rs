// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Magic Surge {R}{R}
//! Instant
//!
//! Destroy target permanent an opponent controls. Its controller reveals cards from the top of
//! their library until they reveal a permanent card that shares a card type with that permanent.
//! They put that card onto the battlefield and the rest on the bottom of their library in a random
//! order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildMagicSurge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Whose(
            &Players::EachOpponent,
        )))
        .effect(&sequence(&[
            destroy(target()),
            reveal_until_then(
                controller_of(target()),
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::SharesCardTypeWith(&target()),
                ]),
                &Revealed::new(
                    PutTo::Battlefield { tapped: false },
                    LibraryRest::Bottom(LibraryOrder::Random),
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Permanent)),
    ])])
    .card();
