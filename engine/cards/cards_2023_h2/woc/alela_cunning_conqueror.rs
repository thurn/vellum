// Generated from the card store by `just card header`: notes go below the end marker.
//! Alela, Cunning Conqueror {2}{U}{B}
//! Legendary Creature — Faerie Warlock, 2/4
//!
//! Flying
//! Whenever you cast your first spell during each opponent's turn, create a 1/1 black Faerie Rogue
//! creature token with flying.
//! Whenever one or more Faeries you control deal combat damage to a player, goad target creature
//! that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Alela, Cunning Conqueror
static FAERIE_ROGUE: CardDef = Token::FaerieRogueToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AlelaCunningConqueror
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(1)),
        )
        .triggers_while(&Condition::TurnOf(Players::EachOpponent))
        .effect(&create_tokens(you(), &FAERIE_ROGUE, 1)),
        Ability::triggered(&Trigger::combat_damage_batch(
            Filter::All(&[
                Filter::Subtype(Subtype::Faerie),
                Filter::Whose(&Players::You),
            ]),
            Players::EachPlayer,
        ))
        .target(&TargetSpec::one(TargetKind::Permanent, creature()).that_player_controls())
        .effect(&goad(target())),
    ])
    .card()
    .creating(&[&FAERIE_ROGUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
