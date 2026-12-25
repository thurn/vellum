// Generated from the card store by `just card header`: notes go below the end marker.
//! Annex Sentry {2}{W}
//! Artifact Creature — Phyrexian Cleric, 1/4
//!
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! When this creature enters, exile target artifact or creature an opponent controls with mana
//! value 3 or less until this creature leaves the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnnexSentry
    .abilities(&[
        Ability::toxic(1),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                    ]),
                    Filter::Whose(&Players::EachOpponent),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
