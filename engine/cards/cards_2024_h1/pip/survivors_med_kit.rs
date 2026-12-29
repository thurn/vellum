// Generated from the card store by `just card header`: notes go below the end marker.
//! Survivor's Med Kit {1}
//! Artifact
//!
//! {1}, {T}: Choose one that hasn't been chosen —
//! • Stimpak — Draw a card.
//! • Fancy Lads Snack Cakes — Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! • RadAway — Target player loses all rad counters. Sacrifice this artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::SurvivorsMedKit
    .abilities(&[Ability::activated_modal(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &Modal::choose(
            ModeCount::ONE_UNCHOSEN,
            &[
                Mode::new(&draw(you(), 1), &[]).costed(ManaCost::NONE, Some("Stimpak")),
                Mode::new(&create_tokens(you(), &FOOD, 1), &[])
                    .costed(ManaCost::NONE, Some("Fancy Lads Snack Cakes")),
                Mode::new(
                    &sequence(&[
                        lose_all_counters_of_kind(target_player(), CounterKind::Rad),
                        sacrifice(this()),
                    ]),
                    &[TargetSpec::player()],
                )
                .costed(ManaCost::NONE, Some("RadAway")),
            ],
        ),
    )])
    .card()
    .creating(&[&FOOD]);
