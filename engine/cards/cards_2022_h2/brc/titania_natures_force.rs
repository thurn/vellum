// Generated from the card store by `just card header`: notes go below the end marker.
//! Titania, Nature's Force {4}{G}{G}
//! Legendary Creature — Elemental, 6/6
//!
//! You may play Forests from your graveyard.
//! Whenever a Forest you control enters, create a 5/3 green Elemental creature token.
//! Whenever an Elemental you control dies, you may mill three cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Titania, Nature's Force
static ELEMENTAL: CardDef = Token::ElementalTokenG.card();

const FOREST_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Forest),
        Filter::Whose(&Players::You),
    ])),
);
const ELEMENTAL_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Elemental),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TitaniaNaturesForce
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayMatchingLandsFrom {
                zone: Zone::Graveyard,
                lands: Filter::Subtype(Subtype::Forest),
            },
            when: When::AsUsual,
        }),
        Ability::triggered(&FOREST_ENTERS).effect(&create_tokens(you(), &ELEMENTAL, 1)),
        Ability::triggered(&ELEMENTAL_DIES).effect(&may(you(), &mill(you(), 3))),
    ])
    .card()
    .creating(&[&ELEMENTAL]);
