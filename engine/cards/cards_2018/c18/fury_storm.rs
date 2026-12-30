// Generated from the card store by `just card header`: notes go below the end marker.
//! Fury Storm {2}{R}{R}
//! Instant
//!
//! When you cast this spell, copy it for each time you've cast your commander from the command zone
//! this game. You may choose new targets for the copies.
//! Copy target instant or sorcery spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuryStorm
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&Effect::CopySpell {
                spells: this(),
                count: Amount::CommanderCasts(you()),
                except: None,
                new_targets: true,
                controller: you(),
            }),
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
            .effect(&copy_spell(target())),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card();
