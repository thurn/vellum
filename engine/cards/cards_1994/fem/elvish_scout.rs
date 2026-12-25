// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Scout {G}
//! Creature — Elf Scout, 1/1
//!
//! {G}, {T}: Untap target attacking creature you control. Prevent all combat damage that would be
//! dealt to and dealt by it this turn.
// End of the generated card header.
// Provisional (unread 33893639696a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishScout
    .abilities(
        &[Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Attacking,
                ]),
            ))
            .effect(&sequence(&[
                Effect::Untap(target()),
                prevent_damage(
                    Recipients::Permanents(target()),
                    Prevention::All,
                    None,
                    PreventSide::ToAndBy,
                    true,
                ),
            ]))],
    )
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
