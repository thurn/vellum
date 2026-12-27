// Generated from the card store by `just card header`: notes go below the end marker.
//! Stoneforge Masterwork {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 for each other creature you control that shares a creature type
//! with it.
//! Equip {2}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each other creature you control that shares a creature type with it": "it" is the equipped
/// creature, which [`Objects::Those`] names, and "other" leaves that creature out.
static ITS_KIN: Amount = Amount::Count(&Objects::ExceptThose(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::SharesCreatureTypeWithObjects(&Objects::Those),
]))));

pub static CARD: CardDef = Printed::StoneforgeMasterwork
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(&ITS_KIN, &ITS_KIN)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MASTERWORK: &str = Card::StoneforgeMasterwork;
    const HUMAN_SHAMAN: &str = Card::SistersOfTheFlame;
    const OTHER_HUMAN_SHAMAN: &str = Card::EternalWitness;
    const HUMAN_WARRIOR: &str = Card::GodosIrregulars;
    const GOBLIN_SHAMAN: &str = Card::GoblinSoothsayer;

    pub const SCENARIOS: &[Scenario] = &[
        // The ruling of January 22, 2016: "The bonus is only +1/+1 per applicable creature, even if
        // it shares more than one creature type with the equipped creature."
        Scenario::new("each creature counts once however many types it shares")
            .interaction(&[
                HUMAN_SHAMAN,
                OTHER_HUMAN_SHAMAN,
                HUMAN_WARRIOR,
                GOBLIN_SHAMAN,
            ])
            .battlefield(
                P0,
                &[
                    MASTERWORK,
                    HUMAN_SHAMAN,
                    OTHER_HUMAN_SHAMAN,
                    HUMAN_WARRIOR,
                    GOBLIN_SHAMAN,
                    Prop::Vanilla,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[OTHER_HUMAN_SHAMAN])
            .actions(&[
                ME.activates(MASTERWORK, 1),
                ME.targets(HUMAN_SHAMAN),
                Resolve,
                ME.pt(HUMAN_SHAMAN, 5, 5),
                ME.pt(OTHER_HUMAN_SHAMAN, 2, 1),
            ]),
    ];
}
