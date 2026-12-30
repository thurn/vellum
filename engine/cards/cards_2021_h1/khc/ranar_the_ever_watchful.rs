// Generated from the card store by `just card header`: notes go below the end marker.
//! Ranar the Ever-Watchful {2}{W}{U}
//! Legendary Creature — Spirit Warrior, 2/3
//!
//! Flying, vigilance
//! The first card you foretell each turn costs {0} to foretell.
//! Whenever one or more cards are put into exile from your hand or a spell or ability you control
//! exiles one or more permanents from the battlefield, create a 1/1 white Spirit creature token
//! with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Ranar the Ever-Watchful
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

static FIRST_FORETELL: RuleChange =
    RuleChange::ability_costs(Players::You, AbilityCost::FIRST_FORETELL_FREE);

pub static CARD: CardDef = Printed::RanarTheEverWatchful
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::rule_change(&FIRST_FORETELL),
        Ability::triggered(&Trigger::exiled_from_hand_or_by_you()).effect(&create_tokens(
            you(),
            &SPIRIT,
            1,
        )),
    ])
    .card()
    .creating(&[&SPIRIT]);
