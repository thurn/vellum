// Generated from the card store by `just card header`: notes go below the end marker.
//! Frodo, Determined Hero {1}{W}
//! Legendary Creature — Halfling Warrior, 2/2
//!
//! Whenever Frodo enters or attacks, you may attach target Equipment you control with mana value 2
//! or 3 to Frodo.
//! During your turn, prevent all damage that would be dealt to Frodo.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

static PREVENT_ALL: Replacement = Replacement {
    replaces: vellum_card::Replaced::Damage(&DamageMatch {
        source: Filter::Any,
        to: Some(Recipients::Permanents(Objects::This)),
        combat: None,
    }),
    rewrite: vellum_card::Rewrite::PreventAll,
};

pub static CARD: CardDef = Printed::FrodoDeterminedHero
    .abilities(&[
        Ability::triggered(&ENTERS_OR_ATTACKS)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                yours(),
                mana_value_at_least(2),
                mana_value_at_most(3),
            ])))
            .effect(&may(you(), &attach(target(), this()))),
        Ability::replacing(&PREVENT_ALL).only_if(&Condition::TurnOf(Players::You)),
    ])
    .card();
