// Generated from the card store by `just card header`: notes go below the end marker.
//! Makeshift Mannequin {3}{B}
//! Instant
//!
//! Return target creature card from your graveyard to the battlefield with a mannequin counter on
//! it. For as long as that creature has a mannequin counter on it, it has "When this creature
//! becomes the target of a spell or ability, sacrifice it."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MakeshiftMannequin
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            put_onto_battlefield(&PutOnto {
                counters: &[(CounterKind::Mannequin, Amount::Fixed(1))],
                ..onto_battlefield(target())
            }),
            modify(
                those(),
                &[Modification::grant(0)],
                Duration::WhileAffectedHas(CounterKind::Mannequin),
            ),
        ]))])
    .grants(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&sacrifice(this())),
    ])
    .card();
