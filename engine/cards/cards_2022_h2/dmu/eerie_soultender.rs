// Generated from the card store by `just card header`: notes go below the end marker.
//! Eerie Soultender {2}{B}
//! Creature — Spirit Cleric, 3/1
//!
//! When this creature enters, mill three cards. (Put the top three cards of your library into your
//! graveyard.)
//! {4}{B}, Exile this card from your graveyard: Return another target creature card from your
//! graveyard to your hand.
// End of the generated card header.
// Phase draft b9a0e37913ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EerieSoultender
    .abilities(&[
        when_enters(&mill(you(), 3)),
        Ability::activated(Cost::of(
            mana("{4}{B}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .target(
            &TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&return_to_hand(target())),
    ])
    .card();
