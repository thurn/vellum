// Generated from the card store by `just card header`: notes go below the end marker.
//! Kethis, the Hidden Hand {W}{B}{G}
//! Legendary Creature — Elf Advisor, 3/4
//!
//! Legendary spells you cast cost {1} less to cast.
//! Exile two legendary cards from your graveyard: Until end of turn, each legendary card in your
//! graveyard gains "You may play this card from your graveyard."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KethisTheHiddenHand
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Supertypes(Supertypes::LEGENDARY),
            SpellCost::Less(1),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::exile(
            2,
            Zone::Graveyard,
            Filter::Supertypes(Supertypes::LEGENDARY),
        )]))
        .effect(&permit_cast(
            you(),
            cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Supertypes(Supertypes::LEGENDARY),
            ),
            Duration::EndOfTurn,
            CastTerms::PLAIN.played(),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
