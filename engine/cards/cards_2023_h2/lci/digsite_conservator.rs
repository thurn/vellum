// Generated from the card store by `just card header`: notes go below the end marker.
//! Digsite Conservator {2}
//! Artifact Creature — Gnome, 2/1
//!
//! Sacrifice this creature: Exile up to four target cards from a single graveyard. Activate only as
//! a sorcery.
//! When this creature dies, you may pay {4}. If you do, discover 4. (Exile cards from the top of
//! your library until you exile a nonland card with mana value 4 or less. Cast it without paying
//! its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCOVER: Effect = discover!(Amount::Fixed(4));

pub static CARD: CardDef = Printed::DigsiteConservator
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::up_to(4, TargetKind::GraveyardCard, Filter::Any).same_owner())
            .effect(&exile(target())),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may_pay(you(), mana("{4}")),
            if_then(if_you_do(), &DISCOVER),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
