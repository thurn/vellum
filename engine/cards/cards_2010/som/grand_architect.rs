// Generated from the card store by `just card header`: notes go below the end marker.
//! Grand Architect {1}{U}{U}
//! Creature — Vedalken Artificer, 1/3
//!
//! Other blue creatures you control get +1/+1.
//! {U}: Target artifact creature becomes blue until end of turn.
//! Tap an untapped blue creature you control: Add {C}{C}. Spend this mana only to cast artifact
//! spells or activate abilities of artifacts.
// End of the generated card header.
// Provisional (unread f07cbb61b7a5, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::GrandArchitect
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::BLUE),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::SetColors(Colors::BLUE)],
                Duration::EndOfTurn,
            )),
        Ability::mana(
            Cost::of_parts(&[CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Colors(Colors::BLUE),
                    ]),
                    other: false,
                    measure: Measure::Count(1),
                },
            )]),
            ManaSet::of(ManaColor::Colorless, 2),
        )
        .spent_only(&ManaRestriction {
            cast: Filter::Types(Types::ARTIFACT),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOf(&Filter::Types(Types::ARTIFACT)),
            rider: None,
        }),
    ])
    .card();
