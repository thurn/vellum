// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessed Reincarnation {3}{U}
//! Instant
//!
//! Exile target creature an opponent controls. That player reveals cards from the top of their
//! library until a creature card is revealed. The player puts that card onto the battlefield, then
//! shuffles the rest into their library.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlessedReincarnation
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
            ))
            .effect(&sequence(&[
                exile(target()),
                reveal_until_then(
                    controller_of(target()),
                    creature(),
                    &Revealed::new(PutTo::Battlefield { tapped: false }, LibraryRest::Shuffled),
                ),
            ])),
        Ability::rebound(),
    ])
    .card();
