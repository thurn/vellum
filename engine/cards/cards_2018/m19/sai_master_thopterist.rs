// Generated from the card store by `just card header`: notes go below the end marker.
//! Sai, Master Thopterist {2}{U}
//! Legendary Creature — Human Artificer, 1/4
//!
//! Whenever you cast an artifact spell, create a 1/1 colorless Thopter artifact creature token with
//! flying.
//! {1}{U}, Sacrifice two artifacts: Draw a card.
// End of the generated card header.
// Phase draft 25400bc7f182: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Sai, Master Thopterist
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SaiMasterThopterist
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&create_tokens(you(), &THOPTER, 1)),
        Ability::activated(Cost::of(
            mana("{1}{U}"),
            &[CostPart::sacrifice_n(Filter::Types(Types::ARTIFACT), 2)],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&THOPTER]);
