// Generated from the card store by `just card header`: notes go below the end marker.
//! Circle of the Land Druid {1}{G}
//! Creature — Gnome Druid, 1/1
//!
//! When this creature enters, you may mill four cards. (You may put the top four cards of your
//! library into your graveyard.)
//! Natural Recovery — When this creature dies, return target land card from your graveyard to your
//! hand.
// End of the generated card header.
// Phase draft 9e57bf659885: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CircleOfTheLandDruid
    .abilities(&[
        when_enters(&may(you(), &mill(you(), 4))),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Natural Recovery")])
    .card();
