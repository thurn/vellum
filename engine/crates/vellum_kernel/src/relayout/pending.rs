//! The open question in another layout: a part of [`super::Relayout`].
//!
//! Implements: none. Converts the open question between storage layouts.

use crate::layout::{Layout, PaymentCost, Queue};
use crate::pending::{LethalAssignment, OutletPayment, SavedBy};
use crate::state::{
    CastStep, Casting, EntryMask as _, ManaAction, ManaActionStart, PayingObjects, Pending,
    hidden_pick_answer, hidden_pick_of,
};

use super::{Relayout, bits, entry_mask, index, number, queue, slot};

fn payment_cost<L: Layout, M: Layout>(cost: PaymentCost<L>) -> PaymentCost<M> {
    cost.map_generic(number)
        .try_map_symbols()
        .expect("payment fits")
}

impl<L: Layout> Relayout for Pending<L> {
    type In<M: Layout> = Pending<M>;

    fn relayout<M: Layout>(&self) -> Pending<M> {
        match self {
            Pending::None => Pending::None,
            &Pending::PlayOrDraw { chooser } => Pending::PlayOrDraw { chooser },
            Pending::Mulligans => Pending::Mulligans,
            Pending::Discard(count) => Pending::Discard(*count),
            &Pending::LegendRule { kept } => Pending::LegendRule { kept: bits(kept) },
            &Pending::OrderEntered { group } => Pending::OrderEntered { group: bits(group) },
            &Pending::EnterPayingLife {
                slot: s,
                face,
                life,
                chosen,
            } => Pending::EnterPayingLife {
                slot: slot(s),
                face,
                life,
                chosen,
            },
            &Pending::EnterChoosing {
                slot: s,
                face,
                page,
                pay_life,
                copied,
                counters,
            } => Pending::EnterChoosing {
                slot: slot(s),
                face,
                page,
                pay_life,
                copied: copied.map(slot),
                counters,
            },
            &Pending::EnterPaying {
                slot: s,
                face,
                pay_life,
                picked,
                copied,
            } => Pending::EnterPaying {
                slot: slot(s),
                face,
                pay_life,
                picked: picked.map(bits),
                copied: copied.map(slot),
            },
            &Pending::EnterCopying {
                slot: s,
                face,
                pay_life,
            } => Pending::EnterCopying {
                slot: slot(s),
                face,
                pay_life,
            },
            &Pending::ManaColor { slot: s, ability } => Pending::ManaColor {
                slot: slot(s),
                ability,
            },
            &Pending::Outlet {
                slot: s,
                ability,
                paid,
            } => Pending::Outlet {
                slot: slot(s),
                ability,
                paid: paid.map(slot),
            },
            Pending::ManaType(choice) => Pending::ManaType(crate::state::ManaType {
                source: choice.source.relayout(),
                player: choice.player,
                kinds: choice.kinds,
                remaining: number(choice.remaining),
                per_choice: number(choice.per_choice),
                production: choice.production.map(|p| crate::state::ManaProduction {
                    words: p.words,
                    exiled_colors: p.exiled_colors,
                    terms: p.terms,
                    multiplier: number(p.multiplier),
                    fixed: p.fixed.map(number),
                    type_produced: number(p.type_produced),
                    if_produced: p.if_produced.map(number),
                    added_as: crate::state::AddedAs {
                        color: p.added_as.color,
                        type_produced: number(p.added_as.type_produced),
                        if_produced: p.added_as.if_produced.map(number),
                    },
                    any_color: number(p.any_color),
                    produced: p.produced,
                    tapped: p.tapped,
                    restricted: p.restricted.map(|mana| mana.relayout()),
                    marks: p.marks,
                    x: p.x,
                    recolored: p.recolored,
                }),
            }),
            &Pending::ManaPrice {
                slot: s,
                ability,
                remaining,
                x,
            } => Pending::ManaPrice {
                slot: slot(s),
                ability,
                remaining,
                x,
            },
            &Pending::Companion { chooser } => Pending::Companion { chooser },
            &Pending::ExileBeforeShuffle { player, card, asks } => Pending::ExileBeforeShuffle {
                player,
                card: crate::relayout::card(card),
                asks,
            },
            &Pending::CommanderColor { slot: s } => Pending::CommanderColor { slot: slot(s) },
            &Pending::CompanionPayment { player, remaining } => {
                Pending::CompanionPayment { player, remaining }
            }
            &Pending::CancelDelayedPayment {
                player,
                delayed,
                remaining,
            } => Pending::CancelDelayedPayment {
                player,
                delayed: index::<M>(Into::<usize>::into(delayed)),
                remaining,
            },
            &Pending::EndEffectPayment {
                player,
                effect,
                remaining,
            } => Pending::EndEffectPayment {
                player,
                effect: index::<M>(Into::<usize>::into(effect)),
                remaining,
            },
            &Pending::UnlockingDoor {
                player,
                slot: s,
                door,
                remaining,
            } => Pending::UnlockingDoor {
                player,
                slot: slot(s),
                door,
                remaining,
            },
            &Pending::ColorForLife(paying) => Pending::ColorForLife(paying.map(slot, number)),
            &Pending::PlottingTop {
                player,
                slot: s,
                remaining,
            } => Pending::PlottingTop {
                player,
                slot: slot(s),
                remaining,
            },
            &Pending::ArrangePiles { group } => Pending::ArrangePiles { group: bits(group) },
            &Pending::CommandZone { chosen } => Pending::CommandZone {
                chosen: bits(chosen),
            },
            &Pending::Exert { attacker } => Pending::Exert {
                attacker: slot(attacker),
            },
            &Pending::PayingPartsToAttack { picked, done } => Pending::PayingPartsToAttack {
                picked: bits(picked),
                done,
            },
            &Pending::PayingPartsToBlock { picked, done } => Pending::PayingPartsToBlock {
                picked: bits(picked),
                done,
            },
            &Pending::Enlist { attacker, seen } => Pending::Enlist {
                attacker: slot(attacker),
                seen,
            },
            &Pending::ChooseProtector { battle } => Pending::ChooseProtector {
                battle: slot(battle),
            },
            &Pending::ChooseSector { creature } => Pending::ChooseSector {
                creature: slot(creature),
            },
            &Pending::KeepTapped {
                kept,
                types,
                teammate,
            } => Pending::KeepTapped {
                kept: bits(kept),
                types,
                teammate,
            },
            &Pending::UntapOfType {
                asked,
                times,
                types,
                kept,
                teammate,
            } => Pending::UntapOfType {
                asked: bits(asked),
                times,
                types,
                kept: bits(kept),
                teammate,
            },
            &Pending::LimitUntap {
                kept,
                picked,
                teammate,
            } => Pending::LimitUntap {
                kept: bits(kept),
                picked: bits(picked),
                teammate,
            },
            Pending::ReplaceDestruction { chosen } => Pending::ReplaceDestruction {
                chosen: queue(chosen.as_slice(), |&(saved, by)| {
                    let by = match by {
                        SavedBy::Regeneration => SavedBy::Regeneration,
                        SavedBy::Object(object) => SavedBy::Object(slot(object)),
                        SavedBy::Player(player) => SavedBy::Player(player),
                    };
                    (slot(saved), by)
                }),
            },
            &Pending::DeclareAttackers {
                attacker,
                done,
                most,
            } => Pending::DeclareAttackers {
                attacker: attacker.map(slot),
                done,
                most,
            },
            &Pending::PayingToAttack { remaining, done } => Pending::PayingToAttack {
                done,
                remaining: vellum_card::ManaCost {
                    generic: number(remaining.generic),
                    symbols: remaining.symbols,
                    x: remaining.x,
                    hybrid: remaining.hybrid,
                },
            },
            &Pending::PayingToBlock { remaining, done } => Pending::PayingToBlock {
                remaining: vellum_card::ManaCost {
                    generic: number(remaining.generic),
                    symbols: remaining.symbols,
                    x: remaining.x,
                    hybrid: remaining.hybrid,
                },
                done,
            },
            &Pending::DeclareBlockers {
                blocker,
                done,
                most,
            } => Pending::DeclareBlockers {
                blocker: blocker.map(slot),
                done,
                most,
            },
            &Pending::AgreeToBlock { done } => Pending::AgreeToBlock { done },
            &Pending::AgreeToAttack { done } => Pending::AgreeToAttack { done },
            Pending::CombatDamage {
                source,
                done,
                lethal,
            } => Pending::CombatDamage {
                source: slot(*source),
                done: bits(*done),
                lethal: queue(lethal.as_slice(), |choice| LethalAssignment {
                    source: slot(choice.source),
                    target: slot(choice.target),
                }),
            },
            Pending::ExactCombatDamage(dividing) => Pending::ExactCombatDamage(dividing.relayout()),
            &Pending::Casting(c) => Pending::Casting(Casting {
                player: c.player,
                kind: c.kind,
                step: match c.step {
                    CastStep::X => CastStep::X,
                    CastStep::Phyrexian => CastStep::Phyrexian,
                    CastStep::ColorForLife => CastStep::ColorForLife,
                    CastStep::LifeForLess { color } => CastStep::LifeForLess { color },
                    CastStep::Replicate { most } => CastStep::Replicate { most: number(most) },
                    CastStep::PayMoreForCounters {
                        most,
                        counter,
                        left,
                    } => CastStep::PayMoreForCounters {
                        most: number(most),
                        counter,
                        left,
                    },
                    CastStep::Repeated { most, index } => CastStep::Repeated {
                        most: number(most),
                        index,
                    },
                    CastStep::GrantedReplicate { most, left } => CastStep::GrantedReplicate {
                        most: number(most),
                        left,
                    },
                    CastStep::Modes(picks) => CastStep::Modes(picks),
                    CastStep::TargetCount => CastStep::TargetCount,
                    CastStep::Divide {
                        place,
                        remaining,
                        most,
                    } => CastStep::Divide {
                        place,
                        remaining: number(remaining),
                        most: number(most),
                    },
                    CastStep::DivideTotal { place, most } => CastStep::DivideTotal {
                        place,
                        most: number(most),
                    },
                    CastStep::Target { left } => CastStep::Target { left },
                    CastStep::Plan => CastStep::Plan,
                    CastStep::Splice => CastStep::Splice,
                    CastStep::GraveyardType => CastStep::GraveyardType,
                    CastStep::Offer => CastStep::Offer,
                    CastStep::TargetType => CastStep::TargetType,
                    CastStep::TargetChooser => CastStep::TargetChooser,
                    CastStep::OpponentTarget(chooser) => CastStep::OpponentTarget(chooser),
                    CastStep::ModeChooser => CastStep::ModeChooser,
                    CastStep::OpponentMode(chooser) => CastStep::OpponentMode(chooser),
                    CastStep::Reduced => CastStep::Reduced,
                    CastStep::CostChoice => CastStep::CostChoice,
                    CastStep::SpendAnyType => CastStep::SpendAnyType,
                    CastStep::GrantedReplicateLife => CastStep::GrantedReplicateLife,
                    CastStep::Gift => CastStep::Gift,
                    CastStep::AssistHelper => CastStep::AssistHelper,
                    CastStep::AssistPay(helper) => CastStep::AssistPay(helper),
                    CastStep::Manual { remaining } => CastStep::Manual {
                        remaining: payment_cost::<L, M>(remaining),
                    },
                    CastStep::PlanAfterMana { cost } => CastStep::PlanAfterMana {
                        cost: payment_cost::<L, M>(cost),
                    },
                    CastStep::Outlet {
                        slot: outlet,
                        ability,
                        paid,
                        payment,
                    } => CastStep::Outlet {
                        slot: slot(outlet),
                        ability,
                        paid: paid.map(slot),
                        payment: match payment {
                            OutletPayment::Plan(cost) => {
                                OutletPayment::Plan(payment_cost::<L, M>(cost))
                            }
                            OutletPayment::Manual(cost) => {
                                OutletPayment::Manual(payment_cost::<L, M>(cost))
                            }
                        },
                    },
                    CastStep::Objects(p) => CastStep::Objects(PayingObjects {
                        part: p.part,
                        graveyard_from: p.graveyard_from,
                        chosen: bits(p.chosen),
                        left: p.left,
                    }),
                    CastStep::ArrangeBottom { part, cards } => CastStep::ArrangeBottom {
                        part,
                        cards: bits(cards),
                    },
                },
                spec: c.spec,
                substituted: c.substituted,
                paid_colors: c.paid_colors,
                paid_hybrid: c.paid_hybrid,
                from: c.from,
                life_symbols: c.life_symbols,
                target_life: c.target_life,
                replicates: number(c.replicates),
                activation_reduction: number(c.activation_reduction),
                packed: c.packed,
            }),
            Pending::ManaAction(action) => Pending::ManaAction(ManaAction {
                start: if let ManaActionStart::Priority(player, option) = action.start {
                    ManaActionStart::Priority(player, option.relayout())
                } else {
                    ManaActionStart::of(&action.start.pending().relayout()).expect("a mana action")
                },
                choice: action.choice,
                record: {
                    let mut record = M::Queue::default();
                    for (i, &entry) in action.record.iter().enumerate() {
                        let entry = if action.random_slots.contains(i) {
                            hidden_pick_answer::<M>(hidden_pick_of::<L>(entry).map(slot))
                        } else {
                            crate::layout::index::<M>(entry.into())
                        };
                        record.push(entry).expect("the record fits the layout");
                    }
                    record
                },
                random: entry_mask::<L, M>(&action.random),
                random_slots: entry_mask::<L, M>(&action.random_slots),
            }),
            Pending::Resolving(r) => Pending::Resolving(r.relayout()),
            Pending::StepActions(r) => Pending::StepActions(r.relayout()),
            Pending::TurnStart(r) => Pending::TurnStart(r.relayout()),
            Pending::ReplacingLoss(r) => Pending::ReplacingLoss(r.relayout()),
            Pending::Returning(r) => Pending::Returning(r.relayout()),
            &Pending::PlayingLand {
                ref paused,
                slot: s,
                face,
                pay_life,
            } => Pending::PlayingLand {
                paused: paused.relayout(),
                slot: slot(s),
                face,
                pay_life,
            },
            &Pending::ApplyingLegendRule { ref paused, kept } => Pending::ApplyingLegendRule {
                paused: paused.relayout(),
                kept: bits(kept),
            },
            &Pending::PlayingUnder {
                player,
                slot: s,
                face,
                costs,
            } => Pending::PlayingUnder {
                player,
                slot: slot(s),
                face,
                costs,
            },
            &Pending::TurningFaceUp {
                slot: s,
                cost,
                payment,
            } => {
                use crate::pending::FaceUpPayment;
                let payment = match payment {
                    FaceUpPayment::ChooseCost { morph } => FaceUpPayment::ChooseCost { morph },
                    FaceUpPayment::Mana(remaining) => FaceUpPayment::Mana(remaining),
                    FaceUpPayment::ChooseX => FaceUpPayment::ChooseX,
                    FaceUpPayment::Objects(p) => FaceUpPayment::Objects(PayingObjects {
                        part: p.part,
                        graveyard_from: p.graveyard_from,
                        chosen: bits(p.chosen),
                        left: p.left,
                    }),
                };
                Pending::TurningFaceUp {
                    slot: slot(s),
                    cost,
                    payment,
                }
            }
        }
    }
}
