//! Records the action being replayed while a question that came up during it, such as the order of
//! mana replacements or the form of a creature turned face up, waits for the player's choice.
//!
//! Implements: none. Stores an action's original question and the answers given during it.

use vellum_card::{Cost, Door, ManaCost, ObjectAbility};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::decision::Opt;
use crate::ids::Seat;
use crate::layout::{Layout, Small};
use crate::mana_memory::RememberedMana;
use crate::object::ObjectRef;
use crate::pending::{
    Casting, ColorForLife, DamageDivision, DoneAttacking, EntryMask as _, FaceUpPayment,
    LethalAssignment, OutletPaid, Pending,
};

/// The pending action before entering an explicit mana activation.
///
/// Append new variants at the end: a state hashes one by its position in this enum, so inserting
/// one changes the canonical hash of existing games.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ManaActionStart<L: Layout> {
    Priority(Seat, Opt<L>),
    Casting(Casting<L>),
    ChangingColor(L::Slot, ObjectAbility),
    Outlet(L::Slot, ObjectAbility, OutletPaid<L>),
    Price(L::Slot, ObjectAbility, ManaCost, u8),
    FacingUp(L::Slot, Cost, FaceUpPayment<L>),
    Companion(Seat, ManaCost),
    Attacking(ManaCost<L::Mana>, DoneAttacking),
    Blocking(ManaCost<L::Mana>, PlayerSet),
    Unlocking(Seat, L::Slot, Door, ManaCost),
    ColorForLife(ColorForLife<L>),
    Plotting(Seat, L::Slot, ManaCost),
    /// The discard to hand size of a player who has discarded this many cards already in this
    /// cleanup step.
    Discarding(u16),
    Canceling(Seat, L::Index, ManaCost),
    EndingEffect(Seat, L::Index, ManaCost),
    /// The legend rule's choice, with the permanents already kept.
    LegendRule(Bitboard<L::Slot>),
    /// The choice of a type of mana.
    Type(ManaType<L>),
    /// [`Pending::DeclareAttackers`].
    DeclaringAttackers(Option<L::Slot>, DoneAttacking, u8),
    /// [`Pending::DeclareBlockers`].
    DeclaringBlockers(Option<L::Slot>, PlayerSet, u8),
    /// [`Pending::AgreeToAttack`].
    AgreeingToAttack(DoneAttacking),
    /// [`Pending::AgreeToBlock`].
    AgreeingToBlock(PlayerSet),
    /// [`Pending::Exert`].
    Exerting(L::Slot),
    /// [`Pending::Enlist`].
    Enlisting(L::Slot, u8),
    /// [`Pending::PayingPartsToAttack`].
    AttackingWithParts(Bitboard<L::Slot>, DoneAttacking),
    /// [`Pending::PayingPartsToBlock`].
    BlockingWithParts(Bitboard<L::Slot>, PlayerSet),
    /// [`Pending::CombatDamage`]: its source, the sources done and the lethal assignments.
    Dividing(
        L::Slot,
        Bitboard<L::Slot>,
        L::Queue<LethalAssignment<L>, 32>,
    ),
    /// [`Pending::ExactCombatDamage`].
    DividingExactly(DamageDivision<L>),
}

impl Copy for ManaActionStart<Small> {}

impl<L: Layout> ManaActionStart<L> {
    pub fn of(pending: &Pending<L>) -> Option<Self> {
        Some(match pending {
            Pending::Casting(casting) => Self::Casting(*casting),
            &Pending::ManaColor { slot, ability } => Self::ChangingColor(slot, ability),
            &Pending::Outlet {
                slot,
                ability,
                paid,
            } => Self::Outlet(slot, ability, paid),
            &Pending::ManaPrice {
                slot,
                ability,
                remaining,
                x,
            } => Self::Price(slot, ability, remaining, x),
            Pending::TurningFaceUp {
                slot,
                cost,
                payment,
            } => Self::FacingUp(*slot, *cost, *payment),
            &Pending::CompanionPayment { player, remaining } => Self::Companion(player, remaining),
            &Pending::CancelDelayedPayment {
                player,
                delayed,
                remaining,
            } => Self::Canceling(player, delayed, remaining),
            &Pending::EndEffectPayment {
                player,
                effect,
                remaining,
            } => Self::EndingEffect(player, effect, remaining),
            &Pending::PayingToAttack { remaining, done } => {
                Self::Attacking(remaining, DoneAttacking(done))
            }
            &Pending::PayingToBlock { remaining, done } => Self::Blocking(remaining, done),
            &Pending::UnlockingDoor {
                player,
                slot,
                door,
                remaining,
            } => Self::Unlocking(player, slot, door, remaining),
            &Pending::ColorForLife(paying) => Self::ColorForLife(paying),
            &Pending::PlottingTop {
                player,
                slot,
                remaining,
            } => Self::Plotting(player, slot, remaining),
            &Pending::Discard(count) => Self::Discarding(count),
            &Pending::LegendRule { kept } => Self::LegendRule(kept),
            &Pending::DeclareAttackers {
                attacker,
                done,
                most,
            } => Self::DeclaringAttackers(attacker, DoneAttacking(done), most),
            &Pending::DeclareBlockers {
                blocker,
                done,
                most,
            } => Self::DeclaringBlockers(blocker, done, most),
            &Pending::AgreeToAttack { done } => Self::AgreeingToAttack(DoneAttacking(done)),
            &Pending::AgreeToBlock { done } => Self::AgreeingToBlock(done),
            &Pending::Exert { attacker } => Self::Exerting(attacker),
            &Pending::Enlist { attacker, seen } => Self::Enlisting(attacker, seen),
            &Pending::PayingPartsToAttack { picked, done } => {
                Self::AttackingWithParts(picked, DoneAttacking(done))
            }
            &Pending::PayingPartsToBlock { picked, done } => Self::BlockingWithParts(picked, done),
            Pending::CombatDamage {
                source,
                done,
                lethal,
            } => Self::Dividing(*source, *done, lethal.clone()),
            Pending::ExactCombatDamage(division) => Self::DividingExactly(division.clone()),
            Pending::None
            | Pending::PlayOrDraw { .. }
            | Pending::Mulligans
            | Pending::EnterPayingLife { .. }
            | Pending::Resolving(_)
            | Pending::StepActions(_)
            | Pending::OrderEntered { .. }
            | Pending::EnterChoosing { .. }
            | Pending::TurnStart(_)
            | Pending::ReplacingLoss(_)
            | Pending::Returning(_)
            | Pending::PlayingLand { .. }
            | Pending::ApplyingLegendRule { .. }
            | Pending::PlayingUnder { .. }
            | Pending::Companion { .. }
            | Pending::CommanderColor { .. }
            | Pending::ExileBeforeShuffle { .. }
            | Pending::ArrangePiles { .. }
            | Pending::CommandZone { .. }
            | Pending::KeepTapped { .. }
            | Pending::LimitUntap { .. }
            | Pending::UntapOfType { .. }
            | Pending::ReplaceDestruction { .. }
            | Pending::ChooseSector { .. }
            | Pending::ChooseProtector { .. }
            | Pending::ManaType(_)
            | Pending::EnterPaying { .. }
            | Pending::EnterCopying { .. }
            | Pending::ManaAction(_) => return None,
        })
    }

    pub fn pending(&self) -> Pending<L> {
        match self {
            Self::Priority(..) => Pending::None,
            Self::Casting(casting) => Pending::Casting(*casting),
            &Self::ChangingColor(slot, ability) => Pending::ManaColor { slot, ability },
            &Self::Outlet(slot, ability, paid) => Pending::Outlet {
                slot,
                ability,
                paid,
            },
            &Self::Price(slot, ability, remaining, x) => Pending::ManaPrice {
                slot,
                ability,
                remaining,
                x,
            },
            Self::FacingUp(slot, cost, payment) => Pending::TurningFaceUp {
                slot: *slot,
                cost: *cost,
                payment: *payment,
            },
            &Self::Discarding(count) => Pending::Discard(count),
            &Self::LegendRule(kept) => Pending::LegendRule { kept },
            Self::Type(choosing) => Pending::ManaType(*choosing),
            &Self::DeclaringAttackers(attacker, DoneAttacking(done), most) => {
                Pending::DeclareAttackers {
                    attacker,
                    done,
                    most,
                }
            }
            &Self::DeclaringBlockers(blocker, done, most) => Pending::DeclareBlockers {
                blocker,
                done,
                most,
            },
            &Self::AgreeingToAttack(DoneAttacking(done)) => Pending::AgreeToAttack { done },
            &Self::AgreeingToBlock(done) => Pending::AgreeToBlock { done },
            &Self::Exerting(attacker) => Pending::Exert { attacker },
            &Self::Enlisting(attacker, seen) => Pending::Enlist { attacker, seen },
            &Self::AttackingWithParts(picked, DoneAttacking(done)) => {
                Pending::PayingPartsToAttack { picked, done }
            }
            &Self::BlockingWithParts(picked, done) => Pending::PayingPartsToBlock { picked, done },
            Self::Dividing(source, done, lethal) => Pending::CombatDamage {
                source: *source,
                done: *done,
                lethal: lethal.clone(),
            },
            Self::DividingExactly(division) => Pending::ExactCombatDamage(division.clone()),
            &Self::Companion(player, remaining) => Pending::CompanionPayment { player, remaining },
            &Self::Canceling(player, delayed, remaining) => Pending::CancelDelayedPayment {
                player,
                delayed,
                remaining,
            },
            &Self::EndingEffect(player, effect, remaining) => Pending::EndEffectPayment {
                player,
                effect,
                remaining,
            },
            &Self::Attacking(remaining, DoneAttacking(done)) => {
                Pending::PayingToAttack { remaining, done }
            }
            &Self::ColorForLife(paying) => Pending::ColorForLife(paying),
            &Self::Blocking(remaining, done) => Pending::PayingToBlock { remaining, done },
            &Self::Unlocking(player, slot, door, remaining) => Pending::UnlockingDoor {
                player,
                slot,
                door,
                remaining,
            },
            &Self::Plotting(player, slot, remaining) => Pending::PlottingTop {
                player,
                slot,
                remaining,
            },
        }
    }

    /// Whether this is a question of combat: a declaration, a cost of one, or a damage division.
    pub fn is_combat(&self) -> bool {
        matches!(
            self,
            Self::DeclaringAttackers(..)
                | Self::DeclaringBlockers(..)
                | Self::AgreeingToAttack(_)
                | Self::AgreeingToBlock(_)
                | Self::Exerting(_)
                | Self::Enlisting(..)
                | Self::AttackingWithParts(..)
                | Self::BlockingWithParts(..)
                | Self::Dividing(..)
                | Self::DividingExactly(_)
        )
    }
}

/// An action whose mana activation or discard asks a question, to replay with the replacement choices made so far.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManaAction<L: Layout> {
    pub start: ManaActionStart<L>,
    pub choice: u16,
    /// The answers so far, and among them the random outcomes that `random` marks.
    pub record: L::Queue<L::Index, 32>,
    /// The record's entries, by position, that hold a die rolled or a card picked at random
    /// before the question, which a later run reads back ([`crate::asking`]).
    pub random: L::EntryMask,
    /// Those of `random` that name a slot, which changes with the layout.
    pub random_slots: L::EntryMask,
}

// An action with no random outcome hashes as it did before it could keep one.
impl<L: Layout> core::hash::Hash for ManaAction<L> {
    fn hash<H: core::hash::Hasher>(&self, h: &mut H) {
        (&self.start, self.choice, &self.record).hash(h);
        if !self.random.is_empty() {
            self.random.hash_marks(h);
        }
    }
}

impl Copy for ManaAction<Small> {}

/// Mana that triggered mana abilities add as another color than the type the tap made: their
/// controller has all their colored mana be `color`
/// ([`vellum_card::ManaChange::ColoredBecomes`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct AddedAs<N> {
    /// None while nothing here adds any mana.
    pub color: Option<vellum_card::ManaColor>,
    /// Count of "one mana of any type the tap produced". Each is `color` for a colored type, and
    /// stays colorless for colorless.
    pub type_produced: N,
    /// By type made, how much is added as `color` once if the tap made some of that type.
    pub if_produced: [N; 6],
}

/// The mana still to add from an ability activated at priority.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ManaProduction<L: Layout = Small> {
    /// Text changes of the ability while its source was still in play.
    pub words: vellum_card::Words,
    /// The colors linked to the source before paying any sacrifice cost.
    pub exiled_colors: u8,
    pub terms: &'static [vellum_card::Term],
    pub multiplier: L::Mana,
    pub fixed: [L::Mana; 6],
    pub type_produced: L::Mana,
    /// What the triggered mana abilities that ask for a type of mana add of that type, once the
    /// ability has made some of it ([`vellum_card::ManaChange::Adds`]'s `produced`).
    pub if_produced: [L::Mana; 6],
    pub added_as: AddedAs<L::Mana>,
    pub any_color: L::Mana,
    pub produced: u8,
    pub tapped: bool,
    /// What each unit the ability's own terms add remembers, but its color, for an ability
    /// whose mana is restricted (see CR 106.6). None once only the additions of other effects
    /// are left, which are not restricted.
    pub restricted: Option<RememberedMana<L>>,
    /// The marks of the mana the ability's own terms add ([`crate::mana_memory::marks`]). None
    /// for the additions of other effects.
    pub marks: u8,
    /// The X announced for the ability ([`vellum_card::Amount::X`]), 0 for a cost with no {X}.
    pub x: u8,
    /// The color, as its one bit, that an effect has all the colored mana of the ability's own
    /// terms be ([`vellum_card::ManaChange::ChosenColorInstead`]), or 0 for none.
    pub recolored: u8,
}

/// A choice among the mana kinds an activated or triggered mana ability can add.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ManaType<L: Layout> {
    /// The original source, which may have been sacrificed to activate the ability.
    pub source: ObjectRef<L>,
    pub player: Seat,
    /// The offered kinds, a bit per mana color index.
    pub kinds: u8,
    /// The number of choices left for this term or for triggered additions.
    pub remaining: L::Mana,
    /// The units of the chosen kind added by each answer.
    pub per_choice: L::Mana,
    /// The rest of the activated ability, when this choice contributes to its product.
    pub production: Option<ManaProduction<L>>,
}
