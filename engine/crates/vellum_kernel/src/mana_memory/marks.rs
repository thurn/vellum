//! Marked mana: which of a pool's mana a permanent of a subtype or card type made that some card of
//! the game asks about ([`ManaMark`]), as "for each mana from a Cave spent to cast it" does (see
//! [CR 106.3]): "the source of that mana is the source of that ability".
//!
//! Marked mana is in the pool's counts and pays for anything, as any mana does. A marker entry
//! beside it, flagged [`RestrictionId::MARKED`], says how much mana of one color is marked and
//! by which subtypes, a bit for each subtype, or other kind of source, the game's cards ask about
//! ([`GameTable::mana_marks`]). A payment that no card asks about spends the unmarked mana of a
//! color first, and one that reads the marks spends the marked mana first
//! ([`State::spend_marked_mana`]): the player chooses which mana they spend, and a card
//! that counts marked mana rewards spending more of it. Mana with a spending restriction
//! has an entry of its own, which carries its marks ([`RememberedMana::marks`]).
//!
//! One more mark, [`ASKED_ABOUT`], is of the mana of a permanent that itself asks which spells
//! were cast with it, as "Whenever you cast a permanent spell using mana produced by The Myriad
//! Pools" does. Such mana also remembers which permanent made it ([`RememberedMana::maker`]),
//! so a marker is about the mana of one of them.
//!
//! The mana of snow permanents has a mark in a game with an {S} in some cost, which only that mana
//! pays (see [CR 107.4h]).
//!
//! A game whose cards ask about no mana's source ([`crate::table::Capability::MarksMana`]) has no marks.
//!
//! [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
//! [CR 107.4h]: https://yawgatog.com/resources/magic-rules/#R1074h
//!
//! Implements: none. Stores which mana the rules marked.

use vellum_card::{
    Ability, Amount, CardDef, Condition, Face, Governed, ManaColor, ManaEvent, Node, Objects,
    PaidAmount, Subtype, TriggerEvent, Types,
};

use crate::stack::AS_PRINTED;

use super::{RememberedMana, RestrictionId, marked_len, restricted_len};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue, UnsignedNumber as _};
use crate::object::ObjectRef;
use crate::player::{ManaPool, Player};
use crate::state::State;
use crate::table::GameTable;

/// The most kinds of source one game's cards may ask of mana ([`ManaMark`]): a bit each in a byte,
/// beside [`ASKED_ABOUT`].
pub const MANA_MARKS: usize = 7;

/// The mark of mana made by a permanent with an ability that triggers as a spell is cast with
/// that permanent's mana ([`vellum_card::Rider::WheneverCast`]), whichever of its mana abilities
/// made it. It is no subtype, so [`State::spend_marked_mana`] does not count it.
pub const ASKED_ABOUT: u8 = 1 << MANA_MARKS;

/// Which permanent mana with the marks `marks` remembers as its maker, if `source` made it.
#[inline]
pub fn maker<L: Layout>(marks: u8, source: ObjectRef<L>) -> Option<ObjectRef<L>> {
    (marks & ASKED_ABOUT != 0).then_some(source)
}

/// What a card asks of the source of mana, which has a mark of its own: a subtype, "mana from a
/// Cave" ([`PaidAmount::ManaSpentFrom`]), or one of some card types, "mana from creatures"
/// ([`PaidAmount::ManaSpentFromType`]). A subtype is also what an activated ability asks of the mana spent
/// on it ([`Condition::ActivationSpentFrom`], [`PaidAmount::ActivationManaFrom`]) and what a cost limits its mana to
/// ([`vellum_card::CastingOption::AlternativeFrom`]), as a card type is
/// ([`Ability::spend_only_mana_from`]). Or a snow permanent, whose mana {S} is
/// ([`PaidAmount::SnowManaSpent`], [`Condition::SpentSnowMana`], [`vellum_card::ManaCost::snow`]).
///
/// [`ManaMark::SnowOfSpellsColor`] is of the mana spent on a spell and never of mana in a pool: snow
/// mana of a color the spell has ([`Condition::SpentSnowManaOfSpellsColor`]), which is known only as
/// it is spent. A game with it marks snow mana as [`ManaMark::Snow`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManaMark {
    Subtype(Subtype),
    Types(Types),
    BasicLand,
    Snow,
    SnowOfSpellsColor,
}

impl ManaMark {
    /// What `node` asks of the source of the mana spent to cast an object, and which object, if
    /// it is an amount or a condition that asks.
    #[must_use]
    pub fn asked(node: Node<'_>) -> Option<(Objects, ManaMark)> {
        if let Node::Amount(Amount::Paid(PaidAmount::ManaSpentFrom { objects, from })) = node {
            Some((*objects, ManaMark::Subtype(*from)))
        } else if let Node::Amount(Amount::Paid(PaidAmount::ManaSpentFromType { objects, from })) =
            node
        {
            Some((*objects, ManaMark::Types(*from)))
        } else if let Node::Amount(Amount::Paid(PaidAmount::SnowManaSpent))
        | Node::Condition(Condition::SpentSnowMana) = node
        {
            Some((Objects::This, ManaMark::Snow))
        } else if let Node::Condition(Condition::SpentSnowManaOfSpellsColor) = node {
            Some((Objects::TriggeredOn, ManaMark::SnowOfSpellsColor))
        } else {
            None
        }
    }
}

/// Whether casting `face` may take mana of snow sources and no other: its mana cost or a cost of one
/// of its casting options has {S}.
#[must_use]
pub fn asks_snow_to_cast(face: &Face) -> bool {
    face.cost.snow() > 0 || (face.casting.iter()).any(|option| option.cost().snow() > 0)
}

/// Whether `ability` lets mana of snow sources be spent as though it were mana of any color.
#[must_use]
pub fn spends_snow_as_any_color(ability: &Ability) -> bool {
    ability.rule().is_some_and(|rule| {
        matches!(
            rule.what,
            Governed::CastFromExile {
                snow_as_any_color: true,
                ..
            }
        )
    })
}

/// What the cards of one game ask of the source of mana.
#[derive(Clone, Debug, Default)]
pub(crate) struct ManaMarks {
    /// Each once, in order of first appearance: the place of each is the number of its bit in
    /// the marks.
    asked: Vec<ManaMark>,
    /// The marks an ability counts of a spell that it triggered on the casting of, a bit each.
    of_spells_cast: u8,
    /// The marks a permanent's ability counts of the mana spent to cast other permanents as they
    /// enter, a bit each.
    of_entrants: u8,
    /// The marks counted on every cast spell for [`vellum_card::Tally::SpellsPaidFrom`], a bit each.
    of_spells_paid_from: u8,
    /// The marks some ability triggers on having paid for a spell or an activated ability
    /// ([`vellum_card::ManaEvent::PaidFromSubtype`]), a bit each.
    of_payments: u8,
}

impl ManaMarks {
    /// The place of `mark` in the marks, a new one if no card asked for it before.
    fn place(&mut self, mark: ManaMark) -> usize {
        let place = self.asked.iter().position(|&of| of == mark);
        let place = place.unwrap_or_else(|| {
            self.asked.push(mark);
            self.asked.len() - 1
        });
        assert!(
            place < MANA_MARKS,
            "a game's cards ask about mana from at most {MANA_MARKS} kinds of source"
        );
        place
    }

    pub(crate) fn of(defs: &[&'static CardDef]) -> ManaMarks {
        let mut marks = ManaMarks::default();
        let abilities = defs
            .iter()
            .flat_map(|def| def.faces)
            .flat_map(|face| face.abilities.iter().chain(face.grants));
        for from in (defs.iter().flat_map(|def| def.faces))
            .flat_map(|face| face.casting)
            .filter_map(|option| option.mana_from())
        {
            marks.place(ManaMark::Subtype(from));
        }
        if defs
            .iter()
            .any(|def| def.faces.iter().any(asks_snow_to_cast))
        {
            marks.place(ManaMark::Snow);
        }
        for ability in abilities {
            if let Some(types) = ability.spends_only_mana_from() {
                marks.place(ManaMark::Types(types));
            }
            if ability.spends_only_mana_from_basic_lands() {
                marks.place(ManaMark::BasicLand);
            }
            if ability.cost().mana.snow() > 0 || spends_snow_as_any_color(ability) {
                marks.place(ManaMark::Snow);
            }
            if let Some(trigger) = ability.trigger()
                && let TriggerEvent::Mana(ManaEvent::PaidFromSubtype(from)) = trigger.event
            {
                let place = marks.place(ManaMark::Subtype(from));
                marks.of_payments |= 1 << place;
            }
            ability.walk(&mut |node| {
                if let Node::Condition(Condition::ActivationSpentFrom(from))
                | Node::Amount(Amount::Paid(PaidAmount::ActivationManaFrom(from))) = node
                {
                    marks.place(ManaMark::Subtype(*from));
                }
                if let Node::Amount(Amount::Tally(_, vellum_card::Tally::SpellsPaidFrom(from), _))
                | Node::Filter(vellum_card::Filter::SpellCastOrdinalThisTurn(
                    vellum_card::CastNumber::ByCasterPaidFrom(_, from),
                )) = node
                {
                    let place = marks.place(ManaMark::Subtype(*from));
                    marks.of_spells_paid_from |= 1 << place;
                }
                if let Node::Filter(vellum_card::Filter::PaidWithManaFrom(from)) = node {
                    let place = marks.place(ManaMark::Types(*from));
                    marks.of_spells_paid_from |= 1 << place;
                }
                let Some((objects, mark)) = ManaMark::asked(node) else {
                    return;
                };
                if mark == ManaMark::SnowOfSpellsColor {
                    marks.place(ManaMark::Snow);
                }
                let place = marks.place(mark);
                if objects == Objects::TriggeredOn {
                    marks.of_spells_cast |= 1 << place;
                } else if objects == Objects::Those {
                    marks.of_entrants |= 1 << place;
                }
            });
        }
        marks
    }
}

impl GameTable {
    /// What the game's cards ask of the source of mana, each at the number of its bit in the
    /// marks of mana.
    #[inline]
    pub fn mana_marks(&self) -> &[ManaMark] {
        &self.mana_marks.asked
    }

    /// The number of the bit of `mark` in the marks of mana, if a card of the game asks it.
    pub fn mana_mark(&self, mark: ManaMark) -> Option<u8> {
        let place = self.mana_marks().iter().position(|&of| of == mark)?;
        u8::try_from(place).ok()
    }

    /// The marks that an ability of some card of the game counts of a spell that it triggered on
    /// the casting of, a bit each: "whenever you cast a creature spell, if three or more mana
    /// from creatures was spent to cast it".
    #[inline]
    pub fn mana_marks_of_spells_cast(&self) -> u8 {
        self.mana_marks.of_spells_cast
    }

    /// The marks that an ability of some card of the game counts of the mana spent to cast other
    /// permanents, as they enter, a bit each: "Other creatures you control enter with an
    /// additional +1/+1 counter on them for each mana from a Treasure spent to cast them." Every
    /// permanent spell remembers them, since the one that asks may arrive after the mana is spent.
    #[inline]
    pub fn mana_marks_of_entrants(&self) -> u8 {
        self.mana_marks.of_entrants
    }

    /// The marks that some ability triggers on having paid for a spell or an activated ability
    /// ([`vellum_card::ManaEvent::PaidFromSubtype`]), a bit each. Every such payment notes them,
    /// but none prefers that mana, since the ability is mostly another player's.
    #[inline]
    pub fn mana_marks_of_payments(&self) -> u8 {
        self.mana_marks.of_payments
    }

    /// The marks counted on every cast spell for [`vellum_card::Tally::SpellsPaidFrom`], a bit
    /// each: every spell remembers whether such mana was spent to cast it, even before the
    /// permanent that asks enters the battlefield.
    #[inline]
    pub fn mana_marks_of_spells_paid_from(&self) -> u8 {
        self.mana_marks.of_spells_paid_from
    }
}

impl<L: Layout> Player<L> {
    /// The markers of the pool's mana made by a permanent of a subtype that a card of the game
    /// asks about ([`State::mark_mana`]).
    #[inline]
    pub fn marked_mana(&self) -> &[RememberedMana<L>] {
        let all = self.remembered.as_slice();
        &all[restricted_len(all)..marked_len(all)]
    }

    /// How much of the pool's mana snow permanents made, the mana with a spending restriction
    /// included: 0 in a game with no card that asks about snow mana, whose mana has no such mark.
    pub fn snow_mana(&self, t: &GameTable) -> u64 {
        let Some(mark) = t.mana_mark(ManaMark::Snow) else {
            return 0;
        };
        let snow = |m: &&RememberedMana<L>| m.marks & (1 << mark) != 0;
        let counted = (self.marked_mana().iter().filter(snow)).map(|m| u64::from(m.chosen_type));
        let restricted = self.remembered_mana().iter().filter(snow).count();
        counted.sum::<u64>() + u64::try_from(restricted).unwrap_or(u64::MAX)
    }

    /// Changes how much each marker marks to what `keep` says, which may give a second amount
    /// that stays marked as another color.
    fn remark(
        &mut self,
        mut keep: impl FnMut(&RememberedMana<L>) -> [(ManaColor, u8); 2],
    ) -> Result<(), Full> {
        let old: Vec<RememberedMana<L>> = self.marked_mana().to_vec();
        self.remembered
            .retain(|m| m.restriction != RestrictionId::MARKED);
        for m in old {
            for (color, count) in keep(&m) {
                if count > 0 {
                    let at = restricted_len(self.remembered.as_slice());
                    let kept = RememberedMana {
                        color,
                        chosen_type: count,
                        ..m
                    };
                    self.remembered.insert(at, kept)?;
                }
            }
        }
        Ok(())
    }

    /// Unmarks as much of the mana of `color` as the pool holds less than is marked: a player
    /// who spends mana spends the unmarked mana first.
    pub(crate) fn unmark_spent(&mut self, color: ManaColor) {
        let mut room = self.mana[color];
        for m in self.remembered.as_mut_slice() {
            if m.restriction == RestrictionId::MARKED && m.color == color {
                let _ = m.take_marked(&mut room);
            }
        }
    }

    /// Follows the marked mana as a step or phase ends: `before` is what the pool held, `held`
    /// what of it no marker of kept mana kept, and `after` what the mana of a color that was not
    /// kept became, if it was not lost ([`State::empty_mana_pools_under`]). Of a color the pool
    /// holds both kept and marked mana of, the marked mana is counted as kept only where there
    /// is more of it than was not kept.
    ///
    /// # Errors
    ///
    /// [`Full`] when the markers of two colors no longer fit.
    #[cold]
    #[inline(never)]
    pub(crate) fn mark_after_step(
        &mut self,
        held: ManaPool<L>,
        after: impl Fn(ManaColor) -> Option<ManaColor>,
    ) -> Result<(), Full> {
        let mut held = held;
        self.remark(|m| {
            let mut kept = *m;
            let color = m.color;
            // Those among the mana that was not kept, which are lost or become another color.
            let _ = kept.take_marked(&mut held[color]);
            let moved = kept.chosen_type;
            let stays = m.chosen_type - moved;
            match after(color) {
                Some(becomes) => [(becomes, moved), (color, stays)],
                None => [(color, stays), (color, 0)],
            }
        })
    }
}

impl<L: Layout> State<L> {
    /// Marks `amount` mana of `color` just added to the player's pool as made by `source`, a
    /// permanent of the subtypes `marks`, a bit each ([`GameTable::mana_marks`]), or one that
    /// asks about its mana ([`ASKED_ABOUT`]).
    ///
    /// # Errors
    ///
    /// [`Full`] when the markers don't fit beside the pool's entries in [`crate::Small`].
    #[cold]
    #[inline(never)]
    pub fn mark_mana(
        &mut self,
        player: Seat,
        color: ManaColor,
        marks: u8,
        amount: L::Mana,
        source: ObjectRef<L>,
    ) -> Result<(), Full> {
        self.add_marker(player, color, marks, amount.to_u64(), maker(marks, source))
    }

    /// [`State::mark_mana`] of `left` mana that remembers `made_by` as its maker.
    pub(super) fn add_marker(
        &mut self,
        player: Seat,
        color: ManaColor,
        marks: u8,
        mut left: u64,
        made_by: Option<ObjectRef<L>>,
    ) -> Result<(), Full> {
        let pool = &mut self.player_mut(player).remembered;
        for marker in pool.as_mut_slice() {
            if marker.restriction == RestrictionId::MARKED
                && marker.color == color
                && marker.marks == marks
                && marker.maker == made_by
            {
                let more = u8::try_from(left).unwrap_or(u8::MAX);
                let more = more.min(u8::MAX - marker.chosen_type);
                marker.chosen_type += more;
                left -= u64::from(more);
            }
        }
        while left > 0 {
            let count = u8::try_from(left).unwrap_or(u8::MAX);
            let marker = RememberedMana {
                color,
                restriction: RestrictionId::MARKED,
                chosen_type: count,
                marks,
                source: L::Card::default(),
                maker: made_by,
                words: AS_PRINTED,
            };
            let at = restricted_len(pool.as_slice());
            pool.insert(at, marker)?;
            left -= u64::from(count);
        }
        Ok(())
    }

    /// Spends `amount` mana of `color` from the player's pool, as [`State::spend_mana`] does,
    /// taking the mana with any of the marks `first` before any other, and otherwise the
    /// unmarked mana first. Returns how much of it had each mark, by the mark's number.
    #[cold]
    #[inline(never)]
    pub fn spend_marked_mana(
        &mut self,
        player: Seat,
        color: ManaColor,
        amount: L::Mana,
        first: u8,
    ) -> [u64; MANA_MARKS] {
        let marked = |s: &Self| {
            let mut by_mark = [0u64; MANA_MARKS];
            for m in s.player(player).marked_mana() {
                for (bit, n) in by_mark.iter_mut().enumerate() {
                    if m.color == color && m.marks & (1 << bit) != 0 {
                        *n += u64::from(m.chosen_type);
                    }
                }
            }
            by_mark
        };
        let before = marked(self);
        let mut wanted = amount;
        for m in self.player_mut(player).remembered.as_mut_slice() {
            if m.restriction == RestrictionId::MARKED && m.color == color && m.marks & first != 0 {
                let count = m.chosen_type;
                let _ = m.take_marked(&mut wanted);
                m.chosen_type = count - m.chosen_type;
            }
        }
        self.spend_mana(player, color, amount);
        let after = marked(self);
        std::array::from_fn(|bit| before[bit] - after[bit])
    }
}
