// Generated from the card store by `just card header`: notes go below the end marker.
//! Bell Borca, Spectral Sergeant {2}{R}{W}
//! Legendary Creature — Spirit Soldier, */5
//!
//! Note the mana value of each card as it's put into exile.
//! Bell Borca's power is equal to the greatest number noted for it this turn.
//! At the beginning of your upkeep, exile the top card of your library. You may play that card this
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BellBorcaSpectralSergeant
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[power_is(&Amount::GreatestExiledThisTurn(this()))],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
