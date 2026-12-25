// Generated from the card store by `just card header`: notes go below the end marker.
//! Gandalf, Friend of the Shire {3}{U}
//! Legendary Creature — Avatar Wizard, 2/4
//!
//! Flash
//! You may cast sorcery spells as though they had flash.
//! Whenever the Ring tempts you, if you chose a creature other than Gandalf as your Ring-bearer,
//! draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GandalfFriendOfTheShire
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Types(Types::SORCERY)),
            when: When::AsInstant,
        }),
        Ability::triggered(&const { Trigger::ring_tempts(Players::You) })
            .only_if(&Condition::ChoseOtherRingBearer)
            .effect(&draw(you(), 1)),
    ])
    .card();
