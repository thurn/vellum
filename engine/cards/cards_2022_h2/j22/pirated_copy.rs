// Generated from the card store by `just card header`: notes go below the end marker.
//! Pirated Copy {4}{U}
//! Creature — Shapeshifter Pirate, 0/0
//!
//! You may have this creature enter as a copy of any creature on the battlefield, except it's a
//! Pirate in addition to its other types and it has "Whenever this creature or another creature
//! with the same name deals combat damage to a player, you draw a card."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

/// Each creature with the copy's current name counts, whoever controls it, and the copy's
/// controller draws.
const NAMESAKE_CONNECTS: Trigger = Trigger::deals_damage(
    Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::SameNameAs(&Objects::This),
    ])),
    Dealing::Combat,
    DealtTo::Player,
);

pub static CARD: CardDef = Printed::PiratedCopy
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &creature(),
        Some(ExceptIx::new(0)),
    ))])
    .grants(&[Ability::triggered(&NAMESAKE_CONNECTS).effect(&draw(you(), 1))])
    .excepts(&[CopyException(&[
        CopyChange::AddSubtype(Subtype::Pirate),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COPY: &str = Card::PiratedCopy;
    const CLONE: &str = Card::Clone;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // "Another creature with the same name" may be an opponent's, and you draw.
        // The Elk that hits you beside it has another name.
        Scenario::new("the creature that Pirated Copy copied draws you a card as it hits you")
            .battlefield(P0, &[Card::Island; 5])
            .hand(P0, &[COPY])
            .battlefield(P1, &[BEARS, Prop::Vanilla])
            .actions(&[
                ME.casts(COPY),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.has_subtype(BEARS, Subtype::Pirate, true),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(BEARS),
                THEM.attacks_with(Prop::Vanilla),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::CombatDamage),
                stack(1),
                Resolve,
                ME.life(16),
                ME.has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Hand, 1),
            ]),
        // The type and the ability are copiable values. With the original gone, the Clone can copy
        // only Pirated Copy, and each of the two draws a card for the one
        // that attacks.
        Scenario::new("a Clone of Pirated Copy draws cards too")
            .interaction(&[CLONE])
            .battlefield(P0, &[Card::Island; 12])
            .hand(P0, &[COPY, CLONE, Prop::Removal])
            .battlefield(P1, &[BEARS])
            .library(P0, &[Card::Island; 6])
            .actions(&[
                ME.casts(COPY),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.casts(Prop::Removal),
                Resolve,
                THEM.controls(BEARS, 0),
                ME.casts(CLONE),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.has_subtype(BEARS, Subtype::Pirate, true),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.done_attacking(),
                ME.chooses(DecisionKind::TriggerOrder, BEARS),
                THEM.life(18),
                stack(2),
                Resolve,
                Resolve,
                // One of the three cards is the turn's draw.
                ME.has_cards(Zone::Hand, 3),
            ]),
    ];
}
