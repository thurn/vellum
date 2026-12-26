// Generated from the card store by `just card header`: notes go below the end marker.
//! Grinning Ignus {2}{R}
//! Creature — Elemental, 2/2
//!
//! {R}, Return this creature to its owner's hand: Add {C}{C}{R}. Activate only as a sorcery.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrinningIgnus
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{R}"), &[CostPart::RETURN_THIS]),
        &[Term::of(ManaColor::Colorless, 2), Term::one(ManaColor::Red)],
    )
    .as_a_sorcery()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const IGNUS: &str = Card::GrinningIgnus;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("returning Grinning Ignus adds {C}{C}{R}")
            .battlefield(P0, &[IGNUS, Card::Mountain])
            .actions(&[
                ME.activates(IGNUS, 0),
                ME.has(Zone::Hand, IGNUS, 1),
                ME.mana(ManaColor::Colorless, 2),
                ME.mana(ManaColor::Red, 1),
            ]),
        Scenario::new("Grinning Ignus is not activated outside a main phase")
            .battlefield(P0, &[IGNUS, Card::Mountain])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.can_activate(IGNUS, false),
            ]),
    ];
}
