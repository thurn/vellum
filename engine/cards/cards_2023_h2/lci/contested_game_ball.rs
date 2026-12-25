// Generated from the card store by `just card header`: notes go below the end marker.
//! Contested Game Ball {2}
//! Artifact
//!
//! Whenever you're dealt combat damage, the attacking player gains control of this artifact and
//! untaps it.
//! {2}, {T}: Draw a card and put a point counter on this artifact. Then if it has five or more
//! point counters on it, sacrifice it and create a Treasure token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static DEALT_COMBAT_DAMAGE: Trigger =
    Trigger::combat_damage_batch(Filter::Types(Types::CREATURE), Players::You);

pub static CARD: CardDef = Printed::ContestedGameBall
    .abilities(&[
        Ability::triggered(&DEALT_COMBAT_DAMAGE).effect(&sequence(&[
            modify(
                this(),
                &[Modification::ControlBy(&Players::ThatPlayer)],
                Duration::Indefinite,
            ),
            Effect::Untap(this()),
        ])),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&sequence(&[
            draw(you(), 1),
            add_counters(this(), CounterKind::Point, 1),
            if_then(
                Condition::Compare(
                    Amount::Counters(this(), CounterKind::Point),
                    Comparison::AtLeast,
                    Amount::Fixed(5),
                ),
                &sequence(&[sacrifice(this()), create_tokens(you(), &TREASURE, 1)]),
            ),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
