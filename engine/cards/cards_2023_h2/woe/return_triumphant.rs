// Generated from the card store by `just card header`: notes go below the end marker.
//! Return Triumphant {1}{W}
//! Sorcery
//!
//! Return target creature card with mana value 3 or less from your graveyard to the battlefield.
//! Create a Young Hero Role token attached to it. (Enchanted creature has "Whenever this creature
//! attacks, if its toughness is 3 or less, put a +1/+1 counter on it." If you put another Role on
//! the creature later, put this one into the graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{YOUNG_HERO_ROLE, create_role};

const RETURNED: PutOnto = PutOnto {
    objects: target(),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::ReturnTriumphant
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[creature(), mana_value_at_most(3), yours()]),
        ))
        .effect(&sequence(&[
            put_onto_battlefield(&RETURNED),
            Effect::Keyword(&create_role(&YOUNG_HERO_ROLE, those())),
        ]))])
    .card()
    .creating(&[&YOUNG_HERO_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
