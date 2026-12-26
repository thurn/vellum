// Generated from the card store by `just card header`: notes go below the end marker.
//! Grasping Current {4}{U}
//! Sorcery
//!
//! Return up to two target creatures to their owner's hand.
//! Search your library and/or graveyard for a card named Jace, Ingenious Mind-Mage, reveal it, and
//! put it into your hand. If you search your library this way, shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraspingCurrent
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            Effect::SearchZones {
                searcher: Players::You,
                owner: &Players::You,
                zones: &[Zone::Library, Zone::Graveyard],
                filter: Filter::Named("Jace, Ingenious Mind-Mage"),
                count: Amount::Fixed(1),
                found: Found::RevealToHand,
                either: true,
            },
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
