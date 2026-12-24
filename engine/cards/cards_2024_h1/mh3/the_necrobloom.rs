// Generated from the card store by `just card header`: notes go below the end marker.
//! The Necrobloom {1}{W}{B}{G}
//! Legendary Creature — Plant, 2/7
//!
//! Landfall — Whenever a land you control enters, create a 0/1 green Plant creature token. If you
//! control seven or more lands with different names, create a 2/2 black Zombie creature token
//! instead.
//! Land cards in your graveyard have dredge 2. (You may return a land card from your graveyard to
//! your hand and mill two cards instead of drawing a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PLANT: CardDef = Token::PlantToken.card();
static ZOMBIE: CardDef = Token::ZombieToken.card();

const LANDS_YOU_CONTROL: Filter = Filter::All(&[land(), yours()]);

/// "If you control seven or more lands with different names".
const SEVEN_NAMES: Condition = Condition::Compare(
    Amount::Distinct(Quality::Name, &permanents(LANDS_YOU_CONTROL)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::TheNecrobloom
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(LANDS_YOU_CONTROL),
        ))
        .landfall()
        .effect(&if_else(
            SEVEN_NAMES,
            &create_tokens(you(), &ZOMBIE, 1),
            &create_tokens(you(), &PLANT, 1),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                land(),
                yours(),
                Filter::InZone(Zone::Graveyard),
            ])),
            condition: None,
            modifications: &[Modification::GrantDredge(2)],
        }),
    ])
    .card()
    .creating(&[&PLANT, &ZOMBIE]);
