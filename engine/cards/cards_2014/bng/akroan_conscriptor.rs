// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroan Conscriptor {4}{R}
//! Creature — Human Shaman, 3/2
//!
//! Heroic — Whenever you cast a spell that targets this creature, gain control of another target
//! creature until end of turn. Untap that creature. It gains haste until end of turn.
// End of the generated card header.
// Phase draft 1fe5026ca5e3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkroanConscriptor
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
