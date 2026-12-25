// Generated from the card store by `just card header`: notes go below the end marker.
//! East-Mark Cavalier {1}{W}
//! Creature — Human Knight, 2/2
//!
//! Vigilance
//! Whenever this creature deals damage to a Goblin or Orc, destroy that creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::EastMarkCavalier
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::This,
        Dealing::Any,
        DealtTo::Permanent(
            &const {
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Subtype(Subtype::Orc),
                ])
            },
        ),
    ))
    .effect(&destroy(that_card()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
