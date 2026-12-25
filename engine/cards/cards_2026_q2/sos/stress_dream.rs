// Generated from the card store by `just card header`: notes go below the end marker.
//! Stress Dream {3}{U}{R}
//! Instant
//!
//! Stress Dream deals 5 damage to up to one target creature. Look at the top two cards of your
//! library. Put one of those cards into your hand and the other on the bottom of your library.
// End of the generated card header.
// Provisional (unread 21af362f941b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StressDream
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            Effect::Dig {
                player: you(),
                library: None,
                look: Amount::Fixed(2),
                take: taken_into_hand(1),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Bottom(LibraryOrder::Any),
            },
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
