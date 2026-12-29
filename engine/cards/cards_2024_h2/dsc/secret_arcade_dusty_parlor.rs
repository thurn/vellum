// Generated from the card store by `just card header`: notes go below the end marker.
//! Secret Arcade {4}{W}
//! Enchantment — Room
//!
//! Nonland permanents you control and permanent spells you control are enchantments in addition to
//! their other types.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Dusty Parlor {2}{W}
//! Enchantment — Room
//!
//! Whenever you cast an enchantment spell, put a number of +1/+1 counters equal to that spell's
//! mana value on up to one target creature.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::SecretArcadeDustyParlor,
    &halves(
        Printed::SecretArcade.abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Not(&Filter::Types(Types::LAND)),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                    Filter::All(&[Filter::Types(Types::PERMANENT), Filter::InZone(Zone::Stack)]),
                ]),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddTypes(Types::ENCHANTMENT)],
        })]),
        Printed::DustyParlor
            .abilities(&[Ability::triggered(&Trigger::casts(
                Players::You,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::ManaValue(Objects::TriggeredOn),
            })])
            .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Spell))])]),
    ),
));
