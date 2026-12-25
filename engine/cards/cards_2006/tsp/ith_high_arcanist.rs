// Generated from the card store by `just card header`: notes go below the end marker.
//! Ith, High Arcanist {5}{W}{U}
//! Legendary Creature — Human Wizard, 3/5
//!
//! Vigilance
//! {T}: Untap target attacking creature. Prevent all combat damage that would be dealt to and dealt
//! by that creature this turn.
//! Suspend 4—{W}{U}
// End of the generated card header.
// Provisional (unread b2e22f044b1c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IthHighArcanist
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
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
            ])),
        Ability::suspend(4, mana("{W}{U}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
