// Generated from the card store by `just card header`: notes go below the end marker.
//! Siege Modification {1}{R}{R}
//! Enchantment — Aura
//!
//! Enchant creature or Vehicle
//! As long as enchanted permanent is a Vehicle, it's a creature in addition to its other types.
//! Enchanted creature gets +3/+0 and has first strike.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SiegeModification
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
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Siege Modification makes an uncrewed Vehicle an 8/4 creature")
                .interaction(&[Card::RenegadeFreighter])
                .battlefield(
                    P0,
                    &[
                        Card::RenegadeFreighter,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::SiegeModification])
                .actions(&[
                    ME.casts(Card::SiegeModification),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Card::RenegadeFreighter),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(12),
                ]),
        ];
}
