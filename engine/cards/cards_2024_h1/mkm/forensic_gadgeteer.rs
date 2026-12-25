// Generated from the card store by `just card header`: notes go below the end marker.
//! Forensic Gadgeteer {2}{U}
//! Creature — Vedalken Artificer Detective, 2/3
//!
//! Whenever you cast an artifact spell, investigate. (Create a Clue token. It's an artifact with
//! "{2}, Sacrifice this token: Draw a card.")
//! Activated abilities of artifacts you control cost {1} less to activate. This effect can't reduce
//! the mana in that cost to less than one mana.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};

static CHEAPER_ARTIFACTS: RuleChange = RuleChange::ability_costs(
    Players::EachPlayer,
    AbilityCost {
        sources: AbilitySources::Matching(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        mana_abilities: true,
        less: 1,
        min_mana: 1,
        more: 0,
        only: CostedAbilities::Any,
        targeting: None,
    },
);

pub static CARD: CardDef = Printed::ForensicGadgeteer
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&investigate()),
        Ability::rule_change(&CHEAPER_ARTIFACTS),
    ])
    .card()
    .creating(&[&CLUE]);
