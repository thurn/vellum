// Generated from the card store by `just card header`: notes go below the end marker.
//! Hylderblade {B}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+1.
//! Void — At the beginning of your end step, if a nonland permanent left the battlefield this turn
//! or a spell was warped this turn, attach this Equipment to target creature you control.
//! Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hylderblade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 1)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::VOID)
            .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
            .effect(&attach(this(), target())),
        Ability::equip(mana("{4}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLADE: &str = Card::Hylderblade;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a void trigger waits on the stack after a creature dies")
                .interaction(&[BOLT])
                .battlefield(P0, &[BLADE, Prop::Vanilla, Prop::Flier, Card::Mountain])
                .hand(P0, &[BOLT])
                .at(1, P0, TurnStep::PostcombatMain)
                .actions(&[
                    ME.casts(BOLT),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    advance_to(1, TurnStep::End),
                    stack(1),
                ]),
        ];
}
