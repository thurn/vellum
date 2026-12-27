// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusionist's Stratagem {3}{U}
//! Instant
//!
//! Exile up to two target creatures you control, then return those cards to the battlefield under
//! their owner's control.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllusionistsStratagem
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&onto_battlefield(those())),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::Stop])
        .refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
