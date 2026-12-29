// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon's Smile {5}{R}{R}
//! Legendary Artifact — Vehicle, 4/5
//!
//! Flying
//! Once during each of your turns, you may pay {0} rather than pay the mana cost for a spell you
//! cast from exile.
//! Whenever Dragon's Smile deals combat damage to a player, that player exiles that many cards from
//! the top of their library. You may play those cards this turn.
//! Crew 3
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonsSmile
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::cast_free_once_each_turn(
            Filter::Any,
            ZoneSet::EXILE,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            exile(top_of_library_amount(&that_player(), &Amount::Carried)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
        Ability::crew(3),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
