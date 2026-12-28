// Generated from the card store by `just card header`: notes go below the end marker.
//! Shredder's Armor {1}{B}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+1.
//! When this Equipment enters, attach it to target creature you control.
//! Equip—Sacrifice another nonland permanent. Activate only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShreddersArmor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::equip_for(Cost::of_parts(&[CostPart::sacrifice_another(Filter::Not(
            &Filter::Types(Types::LAND),
        ))]))
        .once_each_turn(),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARMOR: &str = Card::ShreddersArmor;
    const WEARER: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("equip sacrifices another nonland permanent once a turn")
            .battlefield(P0, &[ARMOR, WEARER, Prop::GreenCreature, Prop::Flier])
            .actions(&[
                ME.activates(ARMOR, 2),
                ME.targets(WEARER),
                ME.chooses(DecisionKind::ChooseObject, Prop::GreenCreature),
                Resolve,
                ME.pt(WEARER, 4, 2),
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ME.can_activate(ARMOR, false),
            ]),
        Scenario::new("a land is no payment for equip")
            .battlefield(P0, &[ARMOR, Card::Swamp])
            .actions(&[
                advance_to(1, TurnStep::PrecombatMain),
                ME.can_activate(ARMOR, false),
            ]),
    ];
}
