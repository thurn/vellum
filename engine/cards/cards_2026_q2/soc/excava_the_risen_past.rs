// Generated from the card store by `just card header`: notes go below the end marker.
//! Excava, the Risen Past {2}{R}{W}
//! Legendary Creature — Spirit Horse, 3/3
//!
//! Flying, haste
//! Whenever Excava attacks, return up to one target artifact, creature, or non-Aura enchantment
//! card with mana value 3 or less from your graveyard to the battlefield with a finality counter on
//! it. It's a 1/1 Spirit creature with flying in addition to its other types. (If a creature with a
//! finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::ExcavaTheRisenPast
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Not(&Filter::Subtype(Subtype::Aura)),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ]),
        ))
        .effect(&put_onto_battlefield(&PutOnto {
            counters: &[(CounterKind::Finality, Amount::Fixed(1))],
            changed: &[
                Modification::AddSubtype(Subtype::Spirit),
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            ..onto_battlefield(target())
        }))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
