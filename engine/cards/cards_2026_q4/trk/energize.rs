// Generated from the card store by `just card header`: notes go below the end marker.
//! Energize {1}{U}
//! Sorcery
//!
//! Return target creature an opponent controls to its owner's hand.
//! Beam me up {3}{U} (You may cast this card from your graveyard for {3}{U} if you also return a
//! creature you control to its owner's hand. Then exile this spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Energize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::beam_me_up(mana("{3}{U}"))])
    .card();
