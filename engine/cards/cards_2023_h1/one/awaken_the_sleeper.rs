// Generated from the card store by `just card header`: notes go below the end marker.
//! Awaken the Sleeper {3}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn. If it's equipped, you may destroy all Equipment attached to that creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::AwakenTheSleeper
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(target(), Filter::Equipped),
                &may(
                    you(),
                    &destroy(permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::AttachedTo(&Objects::Target(SpecIx::new(0))),
                    ]))),
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
        (3, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();
