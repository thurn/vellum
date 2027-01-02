//! The hash of a pending question, in the format the benchmark pins read.
//! Implements: none. Hashes what the kernel stores.

use super::{DoneAttacking, FaceUpPayment, Pending};
use crate::layout::Layout;

// The original derived hash wrote each variant's tag as an isize. The enum now has a
// byte-sized tag in memory, but the benchmark pins still read the original hash format.
impl<L: Layout> std::hash::Hash for Pending<L> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            Self::None => 0_isize.hash(state),
            Self::PlayOrDraw { chooser } => (1_isize, chooser).hash(state),
            Self::Mulligans => 2_isize.hash(state),
            Self::Discard(count) => {
                3_isize.hash(state);
                if *count != 0 {
                    count.hash(state);
                }
            }
            Self::LegendRule { kept } => (4_isize, kept).hash(state),
            Self::EnterPayingLife {
                slot,
                face,
                life,
                chosen,
            } => {
                (5_isize, slot, face, life).hash(state);
                if let Some(chosen) = chosen {
                    chosen.hash(state);
                }
            }
            // `done` is empty in every game whose teams don't share their turns, here and in the
            // payments for an attack, so the hashes of those games are unchanged.
            Self::DeclareAttackers {
                attacker,
                done,
                most,
            } => {
                (6_isize, attacker, DoneAttacking(*done)).hash(state);
                if *most != u8::MAX {
                    most.hash(state);
                }
            }
            // `done` is always empty in a game of two, whose hash is therefore unchanged.
            Self::DeclareBlockers {
                blocker,
                done,
                most,
            } => {
                (7_isize, blocker).hash(state);
                if !done.is_empty() {
                    done.hash(state);
                }
                if *most != u8::MAX {
                    (38_isize, most).hash(state);
                }
            }
            Self::CombatDamage {
                source,
                done,
                lethal,
            } => (8_isize, source, done, lethal).hash(state),
            Self::Casting(casting) => (9_isize, casting).hash(state),
            Self::Resolving(resolving) => (10_isize, resolving).hash(state),
            Self::StepActions(resolving) => (11_isize, resolving).hash(state),
            Self::TurnStart(resolving) => (17_isize, resolving).hash(state),
            Self::ReplacingLoss(resolving) => (38_isize, resolving).hash(state),
            Self::Returning(resolving) => (37_isize, resolving).hash(state),
            Self::PlayingLand {
                paused,
                slot,
                face,
                pay_life,
            } => (47_isize, paused, slot, face, pay_life).hash(state),
            Self::ApplyingLegendRule { paused, kept } => (49_isize, paused, kept).hash(state),
            Self::TurningFaceUp {
                slot,
                cost,
                payment: FaceUpPayment::Mana(remaining),
            } if cost.parts().is_empty() => (13_isize, slot, remaining).hash(state),
            Self::TurningFaceUp {
                slot,
                cost,
                payment,
            } => {
                (13_isize, slot, cost, payment).hash(state);
            }
            Self::OrderEntered { group } => (14_isize, group).hash(state),
            Self::EnterChoosing {
                slot,
                face,
                page,
                pay_life,
                copied,
                counters,
            } => {
                (15_isize, slot, face, page, pay_life).hash(state);
                if let Some(copied) = copied {
                    copied.hash(state);
                }
                if let Some(counters) = counters {
                    counters.hash(state);
                }
            }
            Self::ManaColor { slot, ability } => (16_isize, slot, ability).hash(state),
            Self::ExactCombatDamage(dividing) => (18_isize, dividing).hash(state),
            Self::Companion { chooser } => (19_isize, chooser).hash(state),
            Self::CommanderColor { slot } => (44_isize, slot).hash(state),
            Self::ExileBeforeShuffle { player, card, asks } => {
                (46_isize, player, card, asks).hash(state);
            }
            Self::CompanionPayment { player, remaining } => {
                (20_isize, player, remaining).hash(state);
            }
            Self::CancelDelayedPayment {
                player,
                delayed,
                remaining,
            } => (41_isize, player, delayed, remaining).hash(state),
            Self::EndEffectPayment {
                player,
                effect,
                remaining,
            } => (45_isize, player, effect, remaining).hash(state),
            Self::ArrangePiles { group } => (21_isize, group).hash(state),
            Self::ManaType(choice) => (22_isize, choice).hash(state),
            Self::PayingToAttack { remaining, done } => {
                (23_isize, remaining, DoneAttacking(*done)).hash(state);
            }
            Self::PayingToBlock { remaining, done } => (35_isize, remaining, done).hash(state),
            Self::ManaPrice {
                slot,
                ability,
                remaining,
                x,
            } => {
                (24_isize, slot, ability, remaining).hash(state);
                if *x != 0 {
                    x.hash(state);
                }
            }
            Self::Outlet {
                slot,
                ability,
                paid,
            } => (25_isize, slot, ability, paid).hash(state),
            Self::ManaAction(action) => (27_isize, action).hash(state),
            Self::EnterPaying {
                slot,
                face,
                pay_life,
                picked,
                copied,
            } => {
                (26_isize, slot, face, pay_life, picked).hash(state);
                if let Some(copied) = copied {
                    copied.hash(state);
                }
            }
            Self::EnterCopying {
                slot,
                face,
                pay_life,
            } => (36_isize, slot, face, pay_life).hash(state),
            Self::CommandZone { chosen } => (28_isize, chosen).hash(state),
            Self::Exert { attacker } => (29_isize, attacker).hash(state),
            Self::KeepTapped {
                kept,
                types,
                teammate,
            } => {
                (30_isize, kept).hash(state);
                if !types.is_empty() {
                    types.hash(state);
                }
                // Tagged, so that it hashes apart from `types`. A game without shared turns has none.
                if let Some(teammate) = teammate {
                    ("teammate", teammate).hash(state);
                }
            }
            Self::UntapOfType {
                asked,
                times,
                types,
                kept,
                teammate,
            } => {
                (42_isize, asked, times, types).hash(state);
                if let Some(teammate) = teammate {
                    (kept, teammate).hash(state);
                }
            }
            Self::LimitUntap {
                kept,
                picked,
                teammate,
            } => {
                (33_isize, kept, picked).hash(state);
                if let Some(teammate) = teammate {
                    teammate.hash(state);
                }
            }
            Self::ReplaceDestruction { chosen } => (34_isize, chosen).hash(state),
            Self::Enlist { attacker, seen } => (31_isize, attacker, seen).hash(state),
            Self::ChooseProtector { battle } => (32_isize, battle).hash(state),
            Self::ChooseSector { creature } => (43_isize, creature).hash(state),
            Self::UnlockingDoor {
                player,
                slot,
                door,
                remaining,
            } => (33_isize, player, slot, door, remaining).hash(state),
            Self::ColorForLife(paying) => (35_isize, paying).hash(state),
            Self::PlottingTop {
                player,
                slot,
                remaining,
            } => (36_isize, player, slot, remaining).hash(state),
            Self::AgreeToBlock { done } => (39_isize, done).hash(state),
            Self::PayingPartsToAttack { picked, done } => {
                (40_isize, picked, DoneAttacking(*done)).hash(state);
            }
            Self::PayingPartsToBlock { picked, done } => (44_isize, picked, done).hash(state),
            Self::PlayingUnder {
                player,
                slot,
                face,
                costs,
            } => (48_isize, player, slot, face, costs).hash(state),
            Self::AgreeToAttack { done } => (42_isize, DoneAttacking(*done)).hash(state),
        }
    }
}
