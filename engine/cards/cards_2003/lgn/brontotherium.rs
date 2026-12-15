// Generated from the card store by `just card header`: notes go below the end marker.
//! Brontotherium {4}{G}{G}
//! Creature — Beast, 5/3
//!
//! Trample
//! Provoke (Whenever this creature attacks, you may have target creature defending player controls
//! untap and block it if able.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Brontotherium
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::PROVOKE])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BRONTOTHERIUM: &str = Card::Brontotherium;
    const BEARS: &str = Prop::GreenCreature;
    const BLOODGHAST: &str = Card::Bloodghast;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Brontotherium provokes a tapped 2/2 and tramples over for 3")
            .battlefield(P0, &[BRONTOTHERIUM])
            .permanents(P1, &[Permanent::new(BEARS).tapped()])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BRONTOTHERIUM),
                Resolve,
                ME.yes(),
                THEM.tapped(BEARS, 0),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.has(Zone::Graveyard, BEARS, 1),
                THEM.life(17),
            ]),
        Scenario::new("Brontotherium untaps a creature that can't block")
            .battlefield(P0, &[BRONTOTHERIUM])
            .permanents(P1, &[Permanent::new(BLOODGHAST).tapped()])
            .interaction(&[BLOODGHAST])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BRONTOTHERIUM),
                Resolve,
                ME.yes(),
                THEM.tapped(BLOODGHAST, 0),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.has(Zone::Battlefield, BLOODGHAST, 1),
                THEM.life(15),
            ]),
        Scenario::new("Brontotherium declining provoke leaves its target tapped")
            .battlefield(P0, &[BRONTOTHERIUM])
            .permanents(P1, &[Permanent::new(BEARS).tapped()])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BRONTOTHERIUM),
                Resolve,
                ME.no(),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.tapped(BEARS, 1),
                THEM.life(15),
            ]),
    ];
}
