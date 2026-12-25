// Generated from the card store by `just card header`: notes go below the end marker.
//! Vincent's Limit Break {1}{B}
//! Instant
//!
//! Tiered (Choose one additional cost.)
//! Until end of turn, target creature you control gains "When this creature dies, return it to the
//! battlefield tapped under its owner's control" and has the chosen base power and toughness.
//! • Galian Beast — {0} — 3/2.
//! • Death Gigas — {1} — 5/2.
//! • Hellmasker — {3} — 7/2.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURE: &[TargetSpec] = &[TargetSpec::permanent(creature_you_control())];

/// The granted "When this creature dies, return it to the battlefield tapped under its owner's
/// control."
const RETURNS: Ability =
    Ability::triggered(&Trigger::DIES).effect(&put_onto_battlefield(&PutOnto {
        objects: this_card_in_graveyard(),
        under: None,
        tapped: true,
        linked: false,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }));

/// A mode's "3/2": the base power and toughness it chooses.
const fn base(modifications: &'static [Modification]) -> Effect {
    modify(target(), modifications, Duration::EndOfTurn)
}

pub static CARD: CardDef = Printed::VincentsLimitBreak
    .abilities(&[Ability::modal(
        &Modal::tiered(&[
            Mode::new(
                &base(&[Modification::SetBasePt(
                    &Amount::Fixed(3),
                    &Amount::Fixed(2),
                )]),
                YOUR_CREATURE,
            )
            .costed(ManaCost::NONE, Some("Galian Beast")),
            Mode::new(
                &base(&[Modification::SetBasePt(
                    &Amount::Fixed(5),
                    &Amount::Fixed(2),
                )]),
                YOUR_CREATURE,
            )
            .costed(mana("{1}"), Some("Death Gigas")),
            Mode::new(
                &base(&[Modification::SetBasePt(
                    &Amount::Fixed(7),
                    &Amount::Fixed(2),
                )]),
                YOUR_CREATURE,
            )
            .costed(mana("{3}"), Some("Hellmasker")),
        ])
        .sharing(&modify(
            target(),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        )),
    )])
    .grants(&[RETURNS])
    .card();
