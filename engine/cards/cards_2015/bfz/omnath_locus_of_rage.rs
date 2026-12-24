// Generated from the card store by `just card header`: notes go below the end marker.
//! Omnath, Locus of Rage {3}{R}{R}{G}{G}
//! Legendary Creature — Elemental, 5/5
//!
//! Landfall — Whenever a land you control enters, create a 5/5 red and green Elemental creature
//! token.
//! Whenever Omnath or another Elemental you control dies, Omnath deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread 669a53bb643a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Omnath, Locus of Rage
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static ELEMENTAL: CardDef = Token::ElementalTokenRg.card();
const TRIGGER_2: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Elemental),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OmnathLocusOfRage
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&create_tokens(you(), &ELEMENTAL, 1)),
        Ability::triggered(&TRIGGER_2)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card()
    .creating(&[&ELEMENTAL]);
