// Generated from the card store by `just card header`: notes go below the end marker.
//! Izzet Charm {U}{R}
//! Instant
//!
//! Choose one —
//! • Counter target noncreature spell unless its controller pays {2}.
//! • Izzet Charm deals 2 damage to target creature.
//! • Draw two cards, then discard two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONCREATURE_SPELL: TargetSpec = TargetSpec::one(
    TargetKind::Spell,
    Filter::Not(&Filter::Types(Types::CREATURE)),
);

pub static CARD: CardDef = Printed::IzzetCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &unless_its_controller_pays(&counter(target()), mana("{2}")),
            &[NONCREATURE_SPELL],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
            &[TargetSpec::creature()],
        ),
        Mode::new(&sequence(&[draw(you(), 2), discard(you(), 2)]), &[]),
    ]))])
    .card();
