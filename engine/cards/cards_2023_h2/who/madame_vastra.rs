// Generated from the card store by `just card header`: notes go below the end marker.
//! Madame Vastra {2}{G}{U}
//! Legendary Creature — Lizard Detective, 3/3
//!
//! Partner with Jenny Flint (When this creature enters, target player may put Jenny Flint into
//! their hand from their library, then shuffle.)
//! Madame Vastra must be blocked if able.
//! Whenever a creature dealt damage by Madame Vastra this turn dies, create a Clue token and a Food
//! token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, FOOD};

/// "Whenever a creature dealt damage by Madame Vastra this turn dies".
const DAMAGED_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::MadameVastra
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Jenny Flint")),
        partner_with_trigger(&may(target_player(), &partner_with_search("Jenny Flint"))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&DAMAGED_DIES).effect(&sequence(&[
            create_tokens(you(), &CLUE, 1),
            create_tokens(you(), &FOOD, 1),
        ])),
    ])
    .card()
    .creating(&[&CLUE, &FOOD]);
