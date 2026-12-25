// Generated from the card store by `just card header`: notes go below the end marker.
//! Roxanne, Starfall Savant {3}{R}{G}
//! Legendary Creature — Cat Druid, 4/3
//!
//! Whenever Roxanne enters or attacks, create a tapped colorless artifact token named Meteorite
//! with "When this token enters, it deals 2 damage to any target" and "{T}: Add one mana of any
//! color."
//! Whenever you tap an artifact token for mana, add one mana of any type that artifact token
//! produced.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static METEORITE: CardDef = Token::Meteorite
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();

static ARTIFACT_TOKEN_MANA: ManaChange = ManaChange::Adds {
    tapped: Tapped::Your(Filter::All(&[
        Filter::Token,
        Filter::Types(Types::ARTIFACT),
    ])),
    added: Added::TypeProduced,
    produced: None,
};

pub static CARD: CardDef =
    Printed::RoxanneStarfallSavant
        .abilities(&[
            Ability::triggered(&Trigger::ENTERS.also(&Trigger::ATTACKS))
                .effect(&create_tapped_tokens(you(), &METEORITE, 1)),
            Ability::mana_change(&ARTIFACT_TOKEN_MANA),
        ])
        .card()
        .creating(&[&METEORITE]);
