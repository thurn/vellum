// Generated from the card store by `just card header`: notes go below the end marker.
//! Agadeem Occultist {2}{B}
//! Creature — Human Shaman Ally, 0/2
//!
//! {T}: Put target creature card from an opponent's graveyard onto the battlefield under your
//! control if its mana value is less than or equal to the number of Allies you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{PutOnto, SpecIx};

pub static CARD: CardDef = Printed::AgadeemOccultist
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Owned(&Players::EachOpponent),
            ]),
        ))
        .effect(&if_then(
            Condition::Is(
                Objects::Target(SpecIx::new(0)),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::AtMost,
                    StatValue::Amount(&Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Ally),
                        Filter::Whose(&Players::You),
                    ])))),
                ),
            ),
            &put_onto_battlefield(&PutOnto {
                objects: target(),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
