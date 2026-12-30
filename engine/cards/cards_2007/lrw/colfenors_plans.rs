// Generated from the card store by `just card header`: notes go below the end marker.
//! Colfenor's Plans {2}{B}{B}
//! Enchantment
//!
//! When this enchantment enters, exile the top seven cards of your library face down.
//! You may look at the cards exiled with this enchantment, and you may play lands and cast spells
//! from among those cards.
//! Skip your draw step.
//! You can't cast more than one spell each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColfenorsPlans
    .abilities(&[
        when_enters(&Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::ExileFaceDownLinked(top_of_library(&Players::You, 7)),
        ))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::LookAtExiledWithThis,
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastExiledWithThis {
                flash: false,
                any_mana: false,
                lands: true,
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TakeStep(TurnStep::Draw),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpellCap {
                spells: Filter::Any,
                limit: 1,
            },
            when: When::Never,
        }),
    ])
    .card();
