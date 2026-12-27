// Generated from the card store by `just card header`: notes go below the end marker.
//! Starfield of Nyx {4}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, you may return target enchantment card from your graveyard to
//! the battlefield.
//! As long as you control five or more enchantments, each other non-Aura enchantment you control is
//! a creature in addition to its other types and has base power and base toughness each equal to
//! its mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarfieldOfNyx
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&may(you(), &return_to_battlefield(target()))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Not(&Filter::Subtype(Subtype::Aura)),
                Filter::Whose(&Players::You),
            ]))),
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(5),
            )),
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(
                    &Amount::ManaValue(Objects::Those),
                    &Amount::ManaValue(Objects::Those),
                ),
            ],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
