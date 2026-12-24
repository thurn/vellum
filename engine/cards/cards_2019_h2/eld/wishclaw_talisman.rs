// Generated from the card store by `just card header`: notes go below the end marker.
//! Wishclaw Talisman {1}{B}
//! Artifact
//!
//! This artifact enters with three wish counters on it.
//! {1}, {T}, Remove a wish counter from this artifact: Search your library for a card, put it into
//! your hand, then shuffle. An opponent gains control of this artifact. Activate only during your
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WishclawTalisman
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Wish,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Wish)],
        ))
        .during_your_turn()
        .effect(&sequence(&[
            search(you(), Filter::Any, Found::ToHand),
            choose_value(you(), ChosenKind::Opponent),
            modify(
                this(),
                &[Modification::ControlBy(&Players::Chosen)],
                Duration::Indefinite,
            ),
        ])),
    ])
    .card();
