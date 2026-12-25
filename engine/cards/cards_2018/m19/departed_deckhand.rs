// Generated from the card store by `just card header`: notes go below the end marker.
//! Departed Deckhand {1}{U}
//! Creature — Spirit Pirate, 2/2
//!
//! When this creature becomes the target of a spell, sacrifice it.
//! This creature can't be blocked except by Spirits.
//! {3}{U}: Another target creature you control can't be blocked this turn except by Spirits.
// End of the generated card header.
// Provisional (unread 4806105f2a77, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DepartedDeckhand
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpell,
                    vellum_card::Subject::This,
                )
            },
        )
        .effect(&sacrifice(this())),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::OnlyMatching(&Filter::Subtype(Subtype::Spirit)),
        )),
        Ability::activated(Cost::mana(mana("{3}{U}")))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&change_rule(
                &blocked_by(
                    target(),
                    BlockedBy::OnlyMatching(&Filter::Subtype(Subtype::Spirit)),
                ),
                Duration::EndOfTurn,
            )),
    ])
    .card();
