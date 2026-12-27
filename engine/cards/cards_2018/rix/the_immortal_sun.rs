// Generated from the card store by `just card header`: notes go below the end marker.
//! The Immortal Sun {6}
//! Legendary Artifact
//!
//! Players can't activate planeswalkers' loyalty abilities.
//! At the beginning of your draw step, draw an additional card.
//! Spells you cast cost {1} less to cast.
//! Creatures you control get +1/+1.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheImmortalSun
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateLoyaltyAbilities(permanents(Filter::Types(
                Types::PLANESWALKER,
            ))),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::You)).effect(&draw(you(), 1)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
