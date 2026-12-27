// Generated from the card store by `just card header`: notes go below the end marker.
//! Bludgeon Brawl {2}{R}
//! Enchantment
//!
//! Each noncreature, non-Equipment artifact is an Equipment with equip {X} and "Equipped creature
//! gets +X/+0," where X is that artifact's mana value.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ITS_MANA_VALUE: Amount = Amount::ManaValue(Objects::This);

pub static CARD: CardDef = Printed::BludgeonBrawl
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Not(&Filter::Types(Types::CREATURE)),
            Filter::Not(&Filter::Subtype(Subtype::Equipment)),
        ])),
        condition: None,
        modifications: &[
            Modification::AddSubtype(Subtype::Equipment),
            Modification::grant(0),
            Modification::grant(1),
        ],
    })])
    .grants(&[
        Ability::equip_for(Cost::part(&CostPart::GenericMana(&ITS_MANA_VALUE))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(&ITS_MANA_VALUE, &Amount::Fixed(0))],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BRAWL: &str = Card::BludgeonBrawl;
    const INGOT: &str = Card::DarksteelIngot;
    const RELIC: &str = Card::DarksteelRelic;
    const BEARS: &str = Prop::GreenCreature;
    const THOPTER: &str = Prop::ColorlessCreature;
    const ISLAND: &str = Card::Island;
    const MOUNTAIN: &str = Card::Mountain;

    /// Which of the abilities given to an artifact is its equip ability.
    const EQUIP: u8 = 0;

    pub const SCENARIOS: &[Scenario] = &[
        // X is the mana value of the artifact, not of the creature with mana value 2 that it is
        // attached to.
        Scenario::new(
            "Bludgeon Brawl equips an artifact with mana value 3 for {3} and gives +3/+0",
        )
        .interaction(&[INGOT])
        .battlefield(P0, &[BRAWL, INGOT, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.has_subtype(INGOT, Subtype::Equipment, true),
            ME.activates_granted(INGOT, EQUIP),
            ME.tapped(MOUNTAIN, 3),
            ME.pt(BEARS, 2, 2),
            Resolve,
            ME.pt(BEARS, 5, 2),
        ]),
        Scenario::new("an artifact with mana value 3 can't be equipped for two mana")
            .interaction(&[INGOT, RELIC])
            .permanents(
                P0,
                &[
                    Permanent::new(BRAWL),
                    Permanent::new(INGOT).tapped(),
                    Permanent::new(RELIC),
                    Permanent::new(BEARS),
                    Permanent::new(MOUNTAIN),
                    Permanent::new(MOUNTAIN),
                ],
            )
            .actions(&[ME.can_activate(RELIC, true), ME.can_activate(INGOT, false)]),
        Scenario::new("an artifact with mana value 0 has equip {0} and adds nothing")
            .interaction(&[RELIC])
            .battlefield(P0, &[BRAWL, RELIC, BEARS])
            .actions(&[
                ME.activates_granted(RELIC, EQUIP),
                Resolve,
                ME.pt(BEARS, 2, 2),
            ]),
        Scenario::new("Bludgeon Brawl leaves artifact creatures and printed Equipment alone")
            .battlefield(P0, &[BRAWL, THOPTER, Prop::Equipment, BEARS, MOUNTAIN])
            .actions(&[
                ME.has_subtype(THOPTER, Subtype::Equipment, false),
                ME.can_activate(THOPTER, false),
                ME.activates(Prop::Equipment, 1),
                ME.targets(BEARS),
                Resolve,
                ME.pt(BEARS, 3, 3),
            ]),
        Scenario::new("an opponent equips their own artifact in their own turn")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[BRAWL])
            .battlefield(P1, &[Prop::Artifact, BEARS, MOUNTAIN])
            .actions(&[
                THEM.activates_granted(Prop::Artifact, EQUIP),
                Resolve,
                THEM.pt(BEARS, 3, 2),
            ]),
        // The second effect finds no artifact that is not an Equipment yet, so there is one bonus.
        Scenario::new("two Bludgeon Brawls give an artifact one bonus")
            .battlefield(P0, &[BRAWL, BRAWL, Prop::Artifact, BEARS, MOUNTAIN])
            .actions(&[
                ME.activates_granted(Prop::Artifact, EQUIP),
                Resolve,
                ME.pt(BEARS, 3, 2),
            ]),
        Scenario::new("an attached artifact that becomes a creature is unattached and stays")
            .interaction(&[Card::EnsoulArtifact])
            .battlefield(
                P0,
                &[BRAWL, Prop::Artifact, BEARS, ISLAND, ISLAND, MOUNTAIN],
            )
            .hand(P0, &[Card::EnsoulArtifact])
            .actions(&[
                ME.activates_granted(Prop::Artifact, EQUIP),
                Resolve,
                ME.pt(BEARS, 3, 2),
                ME.casts(Card::EnsoulArtifact),
                Resolve,
                ME.pt(BEARS, 2, 2),
                ME.pt(Prop::Artifact, 5, 5),
                ME.has_subtype(Prop::Artifact, Subtype::Equipment, false),
            ]),
        Scenario::new("an attached artifact is unattached and stays as Bludgeon Brawl leaves")
            .battlefield(P0, &[BRAWL, Prop::Artifact, BEARS, MOUNTAIN])
            .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.activates_granted(Prop::Artifact, EQUIP),
                Resolve,
                ME.pt(BEARS, 3, 2),
                ME.passes(),
                THEM.casts(Prop::Removal),
                THEM.targets(BRAWL),
                ME.pt(BEARS, 2, 2),
                ME.controls(Prop::Artifact, 1),
                ME.has_subtype(Prop::Artifact, Subtype::Equipment, false),
            ]),
    ];
}
