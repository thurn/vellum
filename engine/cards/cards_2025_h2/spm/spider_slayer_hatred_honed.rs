// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Slayer, Hatred Honed {2}
//! Legendary Artifact Creature — Human Villain, 2/1
//!
//! Whenever Spider-Slayer deals damage to a Spider, destroy that creature.
//! {6}, Exile this card from your graveyard: Create two tapped 1/1 colorless Robot artifact
//! creature tokens with flying.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};
static ROBOT: CardDef = Token::RobotTokenC11.keywords(Keywords::FLYING).card();
pub static CARD: CardDef = Printed::SpiderSlayerHatredHoned
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::This,
            Dealing::Any,
            DealtTo::Permanent(&Filter::Subtype(Subtype::Spider)),
        ))
        .effect(&destroy(Objects::TriggeredOn)),
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::This(CostAction::Exile)]))
            .in_graveyard()
            .effect(&create_tapped_tokens(you(), &ROBOT, 2)),
    ])
    .card()
    .creating(&[&ROBOT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
