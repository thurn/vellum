// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodbraid Marauder {1}{R}
//! Creature — Human Berserker, 3/1
//!
//! This creature can't block.
//! Delirium — This spell has cascade as long as there are four or more card types among cards in
//! your graveyard. (When you cast this spell, exile cards from the top of your library until you
//! exile a nonland card that costs less. You may cast it without paying its mana cost. Put the
//! exiled cards on the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodbraidMarauder
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::grant(0)],
        })
        .on_the_stack(),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .grants(&[Ability::cascade()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
