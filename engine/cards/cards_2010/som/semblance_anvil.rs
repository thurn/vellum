// Generated from the card store by `just card header`: notes go below the end marker.
//! Semblance Anvil {3}
//! Artifact
//!
//! Imprint — When this artifact enters, you may exile a nonland card from your hand.
//! Spells you cast that share a card type with the exiled card cost {2} less to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SemblanceAnvil
    .abilities(&[
        when_enters(&sequence(&[
            may_choose(
                you(),
                cards_in(Zone::Hand, &you(), nonland()),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile_linked(those()),
        ]))
        .imprint(),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::SharesCardTypeWith(&Objects::ExiledWithThis),
            SpellCost::Less(2),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
