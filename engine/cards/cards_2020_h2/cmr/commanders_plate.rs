// Generated from the card store by `just card header`: notes go below the end marker.
//! Commander's Plate {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+3 and has protection from each color that's not in your commander's
//! color identity.
//! Equip commander {3}
//! Equip {5}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COMMANDER: [TargetSpec; 1] = [TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Commander,
    ]),
)];

pub static CARD: CardDef = Printed::CommandersPlate
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::AddProtection(Protection::OutsideCommanderIdentity),
            ],
        }),
        Ability::equip_quality(&COMMANDER, mana("{3}")),
        Ability::equip(mana("{5}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PLATE: &str = Card::CommandersPlate;
    const WEARER: &str = Prop::Vanilla;

    /// P0 equips a creature for {5} and passes, and P1 holds an instant that targets creatures.
    const DUEL: Scenario = Scenario::new("duel")
        .format(GameFormat::Commander)
        .battlefield(
            P0,
            &[
                PLATE,
                WEARER,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .battlefield(P1, &[Card::Mountain, Card::Swamp, Card::Swamp])
        .hand(P1, &[Card::LightningBolt, Card::DoomBlade]);

    const EQUIP: [Action; 3] = [ME.activates(PLATE, 2), Resolve, ME.pt(WEARER, 5, 4)];

    pub const SCENARIOS: &[Scenario] = &[
        DUEL.titled("a green commander leaves a red spell no target")
            .interaction(&[Card::LightningBolt, Card::DoomBlade])
            .command_zone(P0, &[Prop::GreenCreature])
            .command_zone(P1, &[Prop::Flier])
            .actions(&[
                EQUIP[0],
                EQUIP[1],
                EQUIP[2],
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.deciding(DecisionKind::Target, 2),
            ]),
        DUEL.titled("a colorless commander gives protection from all five colors")
            .interaction(&[Card::LightningBolt, Card::DoomBlade, Card::HopeOfGhirapur])
            .command_zone(P0, &[Card::HopeOfGhirapur])
            .command_zone(P1, &[Prop::Flier])
            .actions(&[
                EQUIP[0],
                EQUIP[1],
                EQUIP[2],
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.deciding(DecisionKind::Target, 2),
            ]),
        DUEL.titled("two commanders leave their combined colors open")
            .interaction(&[
                Card::LightningBolt,
                Card::DoomBlade,
                Card::AkiriLineSlinger,
                Card::KydeleChosenOfKruphix,
            ])
            .command_zone(P0, &[Card::AkiriLineSlinger, Card::KydeleChosenOfKruphix])
            .command_zone(P1, &[Prop::Flier])
            .actions(&[
                EQUIP[0],
                EQUIP[1],
                EQUIP[2],
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.deciding(DecisionKind::Target, 3),
            ]),
        Scenario::new("without a commander there is no protection")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    PLATE,
                    WEARER,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                ME.activates(PLATE, 2),
                Resolve,
                ME.pt(WEARER, 5, 4),
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.deciding(DecisionKind::Target, 3),
            ]),
        DUEL.titled("the colors follow the player who controls the Plate")
            .interaction(&[Card::GiantGrowth, Card::HopeOfGhirapur, Card::StealArtifact])
            .command_zone(P0, &[Card::HopeOfGhirapur])
            .command_zone(P1, &[Prop::GreenCreature])
            .battlefield(
                P1,
                &[
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Forest,
                ],
            )
            .hand(P1, &[Card::StealArtifact])
            .library(P1, &[Card::GiantGrowth])
            .actions(&[
                EQUIP[0],
                EQUIP[1],
                EQUIP[2],
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::StealArtifact),
                Resolve,
                THEM.controls(PLATE, 1),
                // Green is now inside the identity of the Plate's controller.
                THEM.casts(Card::GiantGrowth),
                Resolve,
                ME.pt(WEARER, 8, 7),
            ]),
        Scenario::new("equip commander attaches to a commander for {3}")
            .format(GameFormat::Commander)
            .command_zone(P0, &[Prop::GreenCreature])
            .command_zone(P1, &[Prop::Flier])
            .battlefield(
                P0,
                &[
                    PLATE,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.activates(PLATE, 1),
                Resolve,
                ME.pt(Prop::GreenCreature, 5, 5),
            ]),
        Scenario::new("equip commander takes only a commander")
            .format(GameFormat::Commander)
            .command_zone(P0, &[Prop::GreenCreature])
            .command_zone(P1, &[Prop::Flier])
            .battlefield(
                P0,
                &[PLATE, WEARER, Card::Plains, Card::Plains, Card::Plains],
            )
            .actions(&[
                advance_to(1, TurnStep::PrecombatMain),
                ME.can_activate(PLATE, false),
            ]),
    ];
}
