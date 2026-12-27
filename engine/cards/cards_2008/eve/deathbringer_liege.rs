// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathbringer Liege {2}{W/B}{W/B}{W/B}
//! Creature — Horror, 3/4
//!
//! Other white creatures you control get +1/+1.
//! Other black creatures you control get +1/+1.
//! Whenever you cast a white spell, you may tap target creature.
//! Whenever you cast a black spell, you may destroy target creature if it's tapped.
// End of the generated card header.
// Provisional (unread e92979cb745b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::DeathbringerLiege
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::WHITE),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::BLACK),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::WHITE)))
            .target(&TargetSpec::creature())
            .effect(&may(you(), &Effect::Tap(target()))),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLACK)))
            .target(&TargetSpec::creature())
            .effect(&if_then(
                Condition::Is(Objects::Target(SpecIx::new(0)), Filter::Tapped),
                &may(you(), &destroy(target())),
            )),
    ])
    .wordings(&[Wording::of(3).refers(&[(0, Reference::It)])])
    .card();
