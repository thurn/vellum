//! Snapshots of spells and abilities that left the stack without resolving, kept for abilities
//! that copy them or read what they were ([`DepartedSpell`]).
//!
//! Implements: none. The parent module keeps what is known of departed objects.

use super::{Announced, ColorsAndGift};
use crate::fixed::Full;
use crate::layout::{Layout, Number as _, Queue, Small};
use crate::memos::{Memo, Remembered};
use crate::object::ObjectRef;
use crate::query::Copiable;
use crate::reference::Spell;
use crate::rule_changes::RuleKind;
use crate::stack::TriggerInfo;
use crate::state::{AbilityTarget, StackEntry, State};
use crate::table::{Capability, GameTable};

/// The rows of [`DepartedSpell`] a [`Small`] game holds: more spells than this leaving the
/// stack at once while abilities that copy them wait stalls the game into [`crate::Large`].
pub const DEPARTED_SPELLS: usize = 2;

/// The choices a row of [`DepartedSpell`] keeps in a [`Small`] game as the memos they were
/// ([`DepartedSpell::choices`]). A spell with more stalls the game into [`crate::Large`].
pub(crate) const KEPT_CHOICES: usize = 4;

/// What a spell was as it last existed on the stack, kept as it left without resolving
/// (countered, bounced, exiled) while an ability that copies it or reads its mana value
/// or types waits or is on the stack. That ability reads this snapshot
/// (see [CR 113.7a]): "Once activated or triggered, an ability exists on the stack
/// independently of its source." see [CR 608.2h]: "If an effect requires information from the
/// game (such as the number of creatures on the battlefield), the answer is determined only
/// once, when the effect is applied. If the effect requires information from a specific
/// object, including the source of the ability itself, the effect uses the current
/// information of that object if it's in the public zone it was expected to be in; if it's
/// no longer in that zone, or if the effect has moved it from a public zone to a hidden zone,
/// the effect uses the object's last known information." The entry holds what a copy takes
/// besides the copiable values (see [CR 707.10]): its card, face, targets, X and casting options
/// paid. Its object is no longer current. An activated ability that was countered while a
/// trigger that copies it waited is kept the same way ([`State::departed_ability`]), with no
/// copiable values, as an ability has none. So is a mana ability that a trigger copies, which
/// never uses the stack.
///
/// [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DepartedSpell<L: Layout = Small> {
    pub entry: StackEntry<L>,
    pub copiable: Copiable<L>,
    /// The spell's card types, including continuous effects, if a cast trigger can read them.
    pub types: vellum_card::Types,
    /// The spell's colors, including continuous effects, if a cast trigger can read them, as
    /// Ancient Cornucopia's "for each of that spell's colors", and the opponent promised its
    /// gift, if one was (see CR 707.10).
    pub colors_and_gift: ColorsAndGift,
    /// The mana spent to cast the spell ([`crate::Memo::ManaSpent`]), if a cast trigger can
    /// read it, as Prompto Argentum's "if at least four mana was spent to cast it".
    pub mana_spent: L::Count,
    /// The payments of the spell's multikicker cost ([`State::times_kicked`]), which a copy of it
    /// has (see CR 707.10) and a cast trigger can read, as "the number of times that spell was
    /// kicked" does.
    pub times_kicked: L::Count,
    /// The modes, or the creature type for its targets, announced as the spell was cast (see
    /// CR 707.10).
    pub announced: Announced,
    /// The shares announced as the spell was cast or the ability activated (see CR 707.10).
    pub damage_shares: crate::stack::Shares<L>,
    /// The memos of the spell that say what else was chosen and paid as it was cast, read with
    /// [`DepartedSpell::choices`].
    pub(crate) choices: L::Queue<Remembered<L>, KEPT_CHOICES>,
    /// The names that stickers had given it, read with [`DepartedSpell::names`].
    pub(crate) changed_names: L::ChangedNames,
}

impl<L: Layout> std::hash::Hash for DepartedSpell<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.entry.hash(h);
        self.copiable.hash(h);
        self.types.hash(h);
        // Hashed only when kept, so a game with no cast trigger that reads colors hashes as
        // it did before they were kept.
        if self.colors_and_gift != ColorsAndGift::default() {
            self.colors_and_gift.hash(h);
        }
        if self.mana_spent != L::Count::default() {
            self.mana_spent.hash(h);
        }
        if self.times_kicked != L::Count::default() {
            self.times_kicked.hash(h);
        }
        self.announced.hash(h);
        if !self.damage_shares.is_empty() {
            self.damage_shares.hash(h);
        }
        if !self.choices.is_empty() {
            self.choices.hash(h);
        }
    }
}

impl Copy for DepartedSpell<Small> {}

impl<L: Layout> DepartedSpell<L> {
    /// What a copy of the spell remembers besides the other fields (see CR 707.10): the cards
    /// spliced onto it, in order, how often each cost that may be paid any number of times was
    /// paid, and the mana paid for more counters.
    pub fn choices(&self) -> impl Iterator<Item = Memo<L>> + '_ {
        self.choices.iter().map(|kept| kept.memo)
    }
}

impl<L: Layout> State<L> {
    /// What `spell`, a spell that left the stack without resolving, was there, if an ability
    /// that reads it was waiting or on the stack as it left ([`DepartedSpell`]).
    #[inline]
    pub fn departed_spell(&self, spell: ObjectRef<L>) -> Option<&DepartedSpell<L>> {
        (self.departed_spells.iter()).find(|row| row.entry.spell() == Some(spell))
    }

    /// The rows of [`DepartedSpell`], in the order they were written.
    #[inline]
    pub fn departed_spells(&self) -> &[DepartedSpell<L>] {
        self.departed_spells.as_slice()
    }

    /// Keeps `spell`'s stack entry right before a resolving effect removes it from the stack
    /// (see [CR 608.2h]): the resolving spell or ability is no longer on `self.stack`, so
    /// [`Self::keep_departed_spell`] would not see that it names `spell`.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub fn record_departed_spell(&mut self, t: &GameTable, spell: Spell<L>) -> Result<(), Full> {
        if self.departed_spell(spell.into()).is_some() {
            return Ok(());
        }
        let Some(entry) = self.spell_entry(spell).cloned() else {
            return Ok(());
        };
        let shares = crate::stack::Shares::default();
        self.push_departed_spell(t, spell, &entry, shares, true)
    }

    /// Forgets what [`State::record_departed_spell`] kept of `spell`, which the effect did not
    /// remove from the stack after all: its targets may still change there.
    #[cold]
    #[inline(never)]
    pub fn forget_recorded_spell(&mut self, spell: ObjectRef<L>) {
        let mut kept: L::Queue<DepartedSpell<L>, DEPARTED_SPELLS> = Default::default();
        let mut moved: L::Queue<usize, DEPARTED_SPELLS> = Default::default();
        let mut shifted = false;
        for (i, row) in self.departed_spells.iter().enumerate() {
            if row.entry.spell() == Some(spell) {
                moved.push_bounded(usize::MAX);
            } else {
                let to = kept.len();
                shifted |= to != i;
                moved.push_bounded(to);
                // A subset of a queue of the same capacity.
                kept.push_bounded(row.clone());
            }
        }
        self.departed_spells = kept;
        if shifted {
            self.remap_departed_rows(moved.as_slice());
        }
    }

    /// The memos of the spell in `slot` that [`DepartedSpell::choices`] keeps. Only a game with a
    /// card that lets a player make such a choice looks for them.
    pub(super) fn choices_to_keep(
        &self,
        t: &GameTable,
        slot: L::Slot,
    ) -> Result<L::Queue<Remembered<L>, KEPT_CHOICES>, Full> {
        let mut choices: L::Queue<Remembered<L>, KEPT_CHOICES> = Default::default();
        if t.can_either(Capability::Splice, Capability::Replicate)
            || !t.rules_of(RuleKind::PayMoreForCounters).is_empty()
        {
            for memo in self.memos(slot).iter() {
                if matches!(
                    memo,
                    Memo::Spliced(_) | Memo::TimesPaid(..) | Memo::PaidCounters(..)
                ) {
                    choices.push(Remembered { slot, memo })?;
                }
            }
        }
        Ok(choices)
    }

    /// Keeps `entry`, a spell's, just taken off the stack while its card is still in the stack
    /// zone, when a waiting trigger or a stack entry can read its characteristics after it
    /// leaves, or an activated ability whose cost exiles it. Only a game with an ability that reads a departed spell needs a snapshot.
    pub(crate) fn keep_departed_spell(
        &mut self,
        t: &GameTable,
        spell: Spell<L>,
        entry: &StackEntry<L>,
        damage_shares: crate::stack::Shares<L>,
    ) -> Result<(), Full> {
        if !t.can_either(
            Capability::ReadsDepartedSpell,
            Capability::ReadsDepartedTriggeringSpell,
        ) {
            return Ok(());
        }
        if self.departed_spell(spell.into()).is_some() {
            return Ok(());
        }
        let own = t.can(Capability::ReadsDepartedSpell);
        let triggering = t.can(Capability::ReadsDepartedTriggeringSpell);
        let object = Some(spell.into());
        let named =
            self.triggers.iter().any(|tr| {
                (own && tr.of.source == object) || (triggering && tr.info.object == object)
            }) || self.stack.iter().any(|entry| {
                (own && (entry.source() == object || entry.paid() == object))
                    || (triggering && entry.info().is_some_and(|info| info.object == object))
            });
        if !named {
            return Ok(());
        }
        self.push_departed_spell(t, spell, entry, damage_shares, triggering)
    }

    fn push_departed_spell(
        &mut self,
        t: &GameTable,
        spell: Spell<L>,
        entry: &StackEntry<L>,
        damage_shares: crate::stack::Shares<L>,
        triggering: bool,
    ) -> Result<(), Full> {
        let row = DepartedSpell {
            entry: entry.clone(),
            copiable: self.copiable(spell.slot()),
            changed_names: self.names_to_keep(t, spell.slot())?,
            damage_shares,
            announced: Announced::of(
                if t.can(Capability::ModalSpells) {
                    self.spell_modes(spell.slot())
                } else {
                    vellum_card::ModePicks::default()
                },
                self.chosen(spell.slot()),
            ),
            types: if triggering {
                self.types(t, spell.slot())
            } else {
                vellum_card::Types::NONE
            },
            colors_and_gift: ColorsAndGift::of(
                if triggering {
                    self.colors(t, spell.slot())
                } else {
                    vellum_card::Colors::NONE
                },
                self.gift_to(spell.slot()),
                if triggering && t.can(Capability::ColorsSpentOnAnySpell) {
                    self.colors_spent(spell.slot())
                } else {
                    0
                },
            ),
            mana_spent: if triggering {
                L::Count::try_from_u64(u64::from(self.mana_spent(spell.slot())))
                    .ok_or(Full::here())?
            } else {
                L::Count::default()
            },
            times_kicked: if triggering || t.can(Capability::Replicate) {
                self.times_kicked(spell.slot())
            } else {
                L::Count::default()
            },
            choices: self.choices_to_keep(t, spell.slot())?,
        };
        self.departed_spells.push(row)
    }

    /// Whether a trigger waiting or on the stack names the ability at `place` as the one it
    /// triggered on the activation of, and so may still copy it: such a trigger records the
    /// ability's source too, where a ward trigger, which acts on nothing that has left, does
    /// not.
    pub(crate) fn trigger_acts_on_ability(&self, place: usize) -> bool {
        let names = |info: &TriggerInfo<L>| {
            info.object.is_some() && info.stack_entry() == Some(AbilityTarget::At(place))
        };
        (self.triggers.iter()).any(|tr| names(&tr.info))
            || (self.stack.iter()).any(|entry| entry.info().is_some_and(names))
    }

    /// Keeps `entry`, an ability's just taken off the stack without resolving, for the trigger
    /// that names it ([`State::trigger_acts_on_ability`]), or that of a mana ability, which never
    /// was there, as a player activates it
    /// ([`TriggerInfo::with_ability_off_stack`]).
    #[cold]
    #[inline(never)]
    pub fn keep_departed_ability(
        &mut self,
        entry: &StackEntry<L>,
        damage_shares: crate::stack::Shares<L>,
    ) -> Result<(), Full> {
        self.departed_spells.push(DepartedSpell {
            entry: entry.clone(),
            announced: Announced::of::<L>(self.entry_modes(entry), None),
            damage_shares,
            ..DepartedSpell::default()
        })
    }

    /// The ability that the trigger `info` names, if it left the stack without resolving while
    /// the trigger waited or was on the stack ([`TriggerInfo::with_stack_entry`]), or was a mana
    /// ability ([`TriggerInfo::with_ability_off_stack`]). A countered ability is found by the row
    /// recorded when it left ([`TriggerInfo::departed_row`]); a mana ability, which never used
    /// the stack, is found by its source, the last such ability of that source to leave.
    pub fn departed_ability(&self, info: TriggerInfo<L>) -> Option<&DepartedSpell<L>> {
        if info.stack_entry() != Some(AbilityTarget::Gone) {
            return None;
        }
        if let Some(row) = info.departed_row() {
            return self.departed_spells.as_slice().get(row);
        }
        let source = Some(info.object?);
        (self.departed_spells.iter().rev())
            .find(|row| row.entry.spell().is_none() && row.entry.source() == source)
    }

    /// Repairs the ability targets of the kept spells after the stack entry at `removed` left
    /// from below the top, as for the entries above it: each kept spell's targets named only
    /// places below where it was.
    pub(crate) fn repair_departed_targets(&mut self, removed: usize) {
        for row in self.departed_spells.as_mut_slice() {
            for target in row.entry.targets.as_mut_slice() {
                *target = target.after_removal(removed);
            }
        }
    }

    #[cold]
    #[inline(never)]
    pub(super) fn forget_departed_spells(&mut self) {
        let mut kept: L::Queue<DepartedSpell<L>, DEPARTED_SPELLS> = Default::default();
        let mut moved: L::Queue<usize, DEPARTED_SPELLS> = Default::default();
        let mut shifted = false;
        for (i, row) in self.departed_spells.iter().enumerate() {
            // A spell is named as a trigger's source or object, or as what an activated ability's
            // cost exiled, and an ability by its source or its recorded row.
            let spell = row.entry.spell().or(row.entry.source());
            let keep = self.triggers.iter().any(|tr| {
                tr.of.source == spell
                    || tr.info.object == spell
                    || tr.info.departed_row() == Some(i)
            }) || self.stack.iter().any(|e| {
                e.source() == spell
                    || e.paid() == spell
                    || e.info()
                        .is_some_and(|info| info.object == spell || info.departed_row() == Some(i))
            }) || self.copied_each_upkeep(row)
                || self.waits_in_exile(row);
            if keep {
                let to = kept.len();
                shifted |= to != i;
                moved.push_bounded(to);
                // A subset of a queue of the same capacity.
                kept.push_bounded(row.clone());
            } else {
                moved.push_bounded(usize::MAX);
            }
        }
        self.departed_spells = kept;
        if shifted {
            self.remap_departed_rows(moved.as_slice());
        }
    }

    fn remap_departed_rows(&mut self, moved: &[usize]) {
        let remap = |info: &mut TriggerInfo<L>| {
            if let Some(old) = info.departed_row() {
                *info = match moved.get(old).copied() {
                    Some(new) if new != usize::MAX => info.with_departed_row(new),
                    _ => TriggerInfo {
                        amount: L::Count::ZERO,
                        ..*info
                    },
                };
            }
        };
        for entry in self.stack.as_mut_slice() {
            if let crate::state::StackItem::Triggered { info, .. } = &mut entry.item {
                remap(info);
            }
        }
        for waiting in self.triggers.as_mut_slice() {
            remap(&mut waiting.info);
        }
    }
}
