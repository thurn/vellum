// Generated from the card store by `just card header`: notes go below the end marker.
//! Surtland Frostpyre
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}.
//! {2}{U}{U}{R}, {T}, Sacrifice this land: Scry 2. This land deals 2 damage to each creature.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 29bbf828913a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurtlandFrostpyre
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::of(
            mana("{2}{U}{U}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .effect(&sequence(&[
            scry(you(), 2),
            Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(2),
            },
        ])),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::Name)])])
    .card();
