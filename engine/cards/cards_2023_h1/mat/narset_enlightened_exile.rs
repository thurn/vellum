// Generated from the card store by `just card header`: notes go below the end marker.
//! Narset, Enlightened Exile {1}{U}{R}{W}
//! Legendary Creature — Human Monk, 3/4
//!
//! Creatures you control have prowess.
//! Whenever Narset attacks, exile target noncreature, nonland card with mana value less than
//! Narset's power from a graveyard and copy it. You may cast the copy without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NarsetEnlightenedExile
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Not(&Filter::Types(Types::CREATURE)),
                nonland(),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::LessThan,
                    StatValue::SourcePower,
                ),
            ])))
            .effect(&sequence(&[
                exile(target()),
                may_cast_copy_free(Players::You, those()),
            ])),
    ])
    .grants(&[Ability::prowess()])
    .card();
