// Generated from the card store by `just card header`: notes go below the end marker.
//! Campus Renovation {3}{R}{W}
//! Sorcery
//!
//! Return up to one target artifact or enchantment card from your graveyard to the battlefield.
//! Exile the top two cards of your library. Until the end of your next turn, you may play those
//! cards.
// End of the generated card header.
// Provisional (unread 87c86934e7bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CampusRenovation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]),
            ]),
        ))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            exile(top_of_library(&you(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
