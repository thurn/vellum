// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerial Modification {4}{W}
//! Enchantment — Aura
//!
//! Enchant creature or Vehicle
//! As long as enchanted permanent is a Vehicle, it's a creature in addition to its other types.
//! Enchanted creature gets +2/+2 and has flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerialModification
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Vehicle),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Subtype(Subtype::Vehicle),
            )),
            modifications: &[Modification::AddTypes(Types::CREATURE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Types(Types::CREATURE),
            )),
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Aerial Modification makes an uncrewed Vehicle a 7/6 creature")
                .interaction(&[Card::RenegadeFreighter])
                .battlefield(
                    P0,
                    &[
                        Card::RenegadeFreighter,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P0, &[Card::AerialModification])
                .actions(&[
                    ME.casts(Card::AerialModification),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Card::RenegadeFreighter),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(13),
                ]),
        ];
}
