// Generated from the card store by `just card header`: notes go below the end marker.
//! Draconic Disciple {1}{R}{G}
//! Creature — Human Shaman, 2/2
//!
//! {T}: Add one mana of any color.
//! {7}, {T}, Sacrifice this creature: Create a 5/5 red Dragon creature token with flying.
// End of the generated card header.
// Phase draft 3226e4dfb40e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Draconic Disciple
static DRAGON: CardDef = Token::DragonTokenR55.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DraconicDisciple
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{7}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&create_tokens(you(), &DRAGON, 1)),
    ])
    .card()
    .creating(&[&DRAGON]);
