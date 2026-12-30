// Generated from the card store by `just card header`: notes go below the end marker.
//! Necromancer's Magemark {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Creatures you control that are enchanted get +1/+1.
//! If a creature you control that's enchanted would die, return it to its owner's hand instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENCHANTED_FILTER: Filter =
    Filter::All(&[creature(), yours(), Filter::Enchanted { ours: false }]);
const ENCHANTED: Objects = permanents(ENCHANTED_FILTER);

pub static CARD: CardDef = Printed::NecromancersMagemark
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: ENCHANTED,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::replacing(&Replacement::dies_to(&ENCHANTED_FILTER, Zone::Hand)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MARK: &str = Card::NecromancersMagemark;
    const BOLT: &str = Card::LightningBolt;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        // The Magemark's own creature is enchanted as it dies, so it returns to hand. A creature
        // that no Aura enchants goes to the graveyard.
        Scenario::new("Necromancer's Magemark returns only an enchanted creature to hand")
            .interaction(&[BOLT])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    BEARS,
                    Card::SavannahLions,
                ],
            )
            .hand(P0, &[MARK, BOLT, BOLT])
            .actions(&[
                ME.casts(MARK),
                ME.targets(BEARS),
                Resolve,
                ME.casts(BOLT),
                ME.targets(Card::SavannahLions),
                Resolve,
                ME.has(Zone::Graveyard, Card::SavannahLions, 1),
                ME.casts(BOLT),
                ME.targets(BEARS),
                Resolve,
                ME.has(Zone::Hand, BEARS, 1),
                ME.has(Zone::Graveyard, BEARS, 0),
            ]),
    ];
}
