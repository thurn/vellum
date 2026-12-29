// Generated from the card store by `just card header`: notes go below the end marker.
//! Metamorphosis Fanatic {4}{B}{B}
//! Creature — Human Cleric, 4/4
//!
//! Lifelink
//! When this creature enters, return up to one target creature card from your graveyard to the
//! battlefield with a lifelink counter on it.
//! Miracle {1}{B} (You may cast this card for its miracle cost when you draw it if it's the first
//! card you drew this turn.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::MetamorphosisFanatic
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::Lifelink, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
        Ability::miracle(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Miracle(mana("{1}{B}"))])
    .card();
