// Generated from the card store by `just card header`: notes go below the end marker.
//! Ebony Horse {3}
//! Artifact
//!
//! {2}, {T}: Untap target attacking creature you control. Prevent all combat damage that would be
//! dealt to and dealt by that creature this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EbonyHorse
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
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
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
