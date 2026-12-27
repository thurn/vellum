// Generated from the card store by `just card header`: notes go below the end marker.
//! Parasitic Implant {3}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your upkeep, enchanted creature's controller sacrifices it and you create a
//! 1/1 colorless Phyrexian Myr artifact creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Parasitic Implant
static PHYREXIAN_MYR: CardDef = Token::PhyrexianMyrToken.card();

pub static CARD: CardDef = Printed::ParasiticImplant
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            sacrifice(Objects::AttachedTo),
            create_tokens(you(), &PHYREXIAN_MYR, 1),
        ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&PHYREXIAN_MYR]);
