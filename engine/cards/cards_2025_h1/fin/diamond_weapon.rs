// Generated from the card store by `just card header`: notes go below the end marker.
//! Diamond Weapon {7}{G}{G}
//! Legendary Artifact Creature — Elemental, 8/8
//!
//! This spell costs {1} less to cast for each permanent card in your graveyard.
//! Reach
//! Immune — Prevent all combat damage that would be dealt to Diamond Weapon.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

/// "Each permanent card in your graveyard."
const YOUR_PERMANENT_CARDS: Objects = cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::PERMANENT),
);

static LESS: RuleChange = RuleChange::costs_less_for_each(&Amount::Count(&YOUR_PERMANENT_CARDS));

pub static CARD: CardDef = Printed::DiamondWeapon
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::rule_change(&LESS).on_the_stack(),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                to: Some(Recipients::Permanents(this())),
                combat: Some(true),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Immune")])
    .card();
