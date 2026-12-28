// Generated from the card store by `just card header`: notes go below the end marker.
//! Type-03 Borg Vessel {3}{W}
//! Artifact — Spacecraft, 5/5
//!
//! Artifact spells you cast cost {1} less to cast.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)
//! 7+ | Flying
//! Whenever you cast a spell, create a 1/1 colorless Borg artifact creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Type-03 Borg Vessel
static BORG: CardDef = Token::BorgToken.card();

pub static CARD: CardDef = Printed::Type03BorgVessel
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::ARTIFACT),
            SpellCost::Less(1),
        )),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<7>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::grant(0),
        ])),
    ])
    .grants(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&create_tokens(
            you(),
            &BORG,
            1,
        )),
    ])
    .card()
    .creating(&[&BORG]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
