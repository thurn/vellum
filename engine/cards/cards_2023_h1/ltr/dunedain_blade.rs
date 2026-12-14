// Generated from the card store by `just card header`: notes go below the end marker.
//! Dúnedain Blade {1}{W}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+1.
//! Equip Human {1}
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.

use crate::prelude::*;
/// "Equip Human": a Human you control.
static HUMAN_YOU_CONTROL: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Subtype(Subtype::Human),
]))];

pub static CARD: CardDef = Printed::DunedainBlade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::equip_quality(&HUMAN_YOU_CONTROL, mana("{1}")),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLADE: &str = Card::DunedainBlade;
    const HUMAN: &str = Prop::FlashCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Equip Human offers only Humans you control")
            .battlefield(P0, &[BLADE, HUMAN, Prop::Vanilla, Card::Plains])
            .battlefield(P1, &[HUMAN])
            .actions(&[
                // Only our Human is a legal target for Equip Human {1}.
                ME.activates(BLADE, 1),
                Resolve,
                ME.pt(HUMAN, 5, 3),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
        Scenario::new("Equip Human cannot target a non-Human or an opponent's Human")
            .battlefield(P0, &[BLADE, Prop::Vanilla, Card::Plains])
            .battlefield(P1, &[HUMAN])
            .hand(P0, &[Card::Plains])
            .actions(&[ME.can_activate(BLADE, false)]),
        Scenario::new("Equip {3} can attach Dúnedain Blade to a non-Human creature")
            .battlefield(
                P0,
                &[
                    BLADE,
                    Prop::Vanilla,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .actions(&[ME.activates(BLADE, 2), Resolve, ME.pt(Prop::Vanilla, 4, 2)]),
        Scenario::new("Dúnedain Blade stays attached when the equipped Human loses Human")
            .interaction(&[Card::OkoThiefOfCrowns])
            .battlefield(P0, &[BLADE, HUMAN, Card::OkoThiefOfCrowns, Card::Plains])
            .actions(&[
                ME.activates(BLADE, 1),
                Resolve,
                ME.pt(HUMAN, 5, 3),
                ME.activates(Card::OkoThiefOfCrowns, 1),
                ME.targets(HUMAN),
                Resolve,
                // Now a 3/3 Elk, still equipped with +2/+1 = 5/4.
                ME.pt(HUMAN, 5, 4),
            ]),
        Scenario::new("Dúnedain Blade equip abilities are sorcery speed only")
            .at(1, P0, TurnStep::End)
            .battlefield(P0, &[BLADE, HUMAN, Card::Plains, Card::Plains, Card::Swamp])
            .hand(P0, &[HUMAN])
            .actions(&[ME.can_activate(BLADE, false)]),
    ];
}
