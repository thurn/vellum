//! Mana that remembers: mana a player's pool holds with a restriction on what it may be spent
//! on and a rider it gives the spell it pays for (see [CR 106.6]): "Some spells or abilities that
//! produce mana restrict how that mana can be spent, have an additional effect that affects the
//! spell or ability that mana is spent on, or create a delayed triggered ability (see rule
//! 603.7a) that triggers when that mana is spent. This doesn't affect the mana's type."
//!
//! A card says the restriction as data (`vellum_card`'s [`ManaRestriction`]), on a mana ability
//! or on an instruction of a spell or another ability that adds mana, and a game numbers
//! those its cards name ([`RestrictionId`]) as its table is built, as it numbers rule changes. A
//! pool entry ([`RememberedMana`]) keeps the restriction's number, the mana's kind and what the
//! restriction reads of the mana's source, captured as the mana is made: the source may be gone
//! by the time the mana is spent. A game whose cards make no such mana
//! ([`crate::table::Capability::RemembersMana`]) never has an entry, and its pools are six
//! counts.
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
//!
//! Implements: none. Stores mana with the restrictions and source data the rules use.

pub mod marks;
mod taken;
mod this_turn;

pub use taken::TakenMana;

use std::sync::{Mutex, PoisonError};

use vellum_card::{AlsoPays, CardDef, Duration, ManaColor, ManaRestriction, Words};

use crate::chosen::NONE_CHOSEN;
use crate::event::Event;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number, Queue, Small};
use crate::object::ObjectRef;
use crate::rule_changes::{RuleChanges, RuleKind};
use crate::stack::AS_PRINTED;
use crate::state::State;
use crate::table::GameTable;

/// The entries of mana that remembers one player's pool holds in [`Small`]. One
/// ability makes as many as five at once, a mana of each color. A sixth is [`Full`], which stalls
/// the game into [`crate::Large`], whose pool grows.
pub const REMEMBERED_MANA: usize = 5;

/// The number of a mana restriction in a game: its place among those the game's cards name, in
/// order of first appearance ([`crate::GameTable::restriction`]). The high bit
/// ([`RestrictionId::KEPT`]) flags an entry that marks kept mana, the next one
/// ([`RestrictionId::STAYS`]) an entry of restricted mana that is itself kept, and the reserved
/// number [`RestrictionId::NONE`] is no restriction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct RestrictionId(u8);

impl RestrictionId {
    /// No spending restriction: the number no restriction of a game is given ([`number`]
    /// numbers below it).
    pub const NONE: RestrictionId = RestrictionId(0x3F);

    /// The flag of an entry that marks mana of the pool's own counts that its player doesn't
    /// lose as steps and phases end ([`State::add_kept_mana`]).
    pub const KEPT: u8 = 0x80;

    /// The flag of restricted mana that its player doesn't lose as steps and phases end until
    /// end of turn ([`RestrictionId::until_end_of_turn`]). The entry is the mana itself, not a
    /// marker, so [`RestrictionId::KEPT`] is not set beside it. In a marker the bit is part of
    /// which marker it is.
    const STAYS: u8 = 0x40;

    /// The restriction of a marker of mana kept until end of combat: none, flagged.
    pub const KEPT_UNTIL_END_OF_COMBAT: RestrictionId = RestrictionId(0xFF);

    /// The restriction of a marker of mana kept until end of turn.
    pub const KEPT_UNTIL_END_OF_TURN: RestrictionId = RestrictionId(0xFE);

    #[inline]
    pub fn index(self) -> usize {
        usize::from(self.0 & !(Self::KEPT | Self::STAYS))
    }

    /// This restriction, of mana its player doesn't lose as steps and phases end until end of
    /// turn: "This mana can't be spent to cast nonartifact spells. Until end of turn, you don't
    /// lose this mana as steps and phases end."
    #[inline]
    #[must_use]
    pub const fn until_end_of_turn(self) -> RestrictionId {
        RestrictionId(self.0 | Self::STAYS)
    }

    /// This restriction, of mana that empties with the step or phase as any other does.
    #[inline]
    #[must_use]
    pub(crate) const fn unkept(self) -> RestrictionId {
        RestrictionId(self.0 & !Self::STAYS)
    }

    /// Whether the entry is restricted mana that its player doesn't lose until end of turn
    /// ([`RestrictionId::until_end_of_turn`]). A marker is no mana of its own, so it never is.
    #[inline]
    #[must_use]
    pub const fn lasts_until_end_of_turn(self) -> bool {
        self.0 & (Self::KEPT | Self::STAYS) == Self::STAYS
    }

    /// Whether the entry is restricted mana that stays in the pool as a step ends that keeps
    /// what `keeps` says.
    #[inline]
    pub(crate) const fn stays(self, keeps: Keeps) -> bool {
        keeps.turn && self.lasts_until_end_of_turn()
    }

    /// The restriction of a marker of mana made by a permanent of a subtype that a card of the
    /// game asks about ([`marks`]): none, flagged. No step keeps mana for it.
    pub const MARKED: RestrictionId = RestrictionId(0xFD);

    /// Whether the entry is a marker of mana in the pool's counts: kept mana, or
    /// [`RestrictionId::MARKED`].
    #[inline]
    pub const fn kept(self) -> bool {
        self.0 & Self::KEPT != 0
    }

    /// Whether the entry marks kept mana that is still kept as a step ends that keeps what
    /// `keeps` says.
    #[inline]
    pub(crate) fn lasts(self, keeps: Keeps) -> bool {
        match self {
            Self::KEPT_UNTIL_END_OF_COMBAT => keeps.combat,
            Self::KEPT_UNTIL_END_OF_TURN => keeps.turn,
            _ => false,
        }
    }
}

/// Which kept mana stays as a step or phase ends (see CR 106.4: "Each player's mana pool
/// empties at the end of each step and phase").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keeps {
    /// Mana kept until end of combat.
    pub combat: bool,
    /// Mana kept until end of turn.
    pub turn: bool,
}

/// One mana a pool holds that remembers what it may be spent on (see CR 106.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RememberedMana<L: Layout = Small> {
    /// Its kind: the restriction doesn't change it (see CR 106.6).
    pub color: ManaColor,
    /// What it may be spent on, and what it does to the spell it pays for.
    pub restriction: RestrictionId,
    /// The creature type its source had chosen as it made the mana, by the game's number of
    /// it ([`crate::chosen::ChosenValue::number`]), or [`crate::chosen::ANOTHER`] for a type no card of the
    /// game names or a source that had chosen none: read only by a restriction to spells of
    /// the chosen type. A marker of kept mana has no restriction to read it, and holds here
    /// how much mana of its color it marks ([`State::add_kept_mana`]).
    pub chosen_type: u8,
    /// The subtypes of the permanent that made it, a bit for each the game's cards ask about
    /// ([`marks`]).
    pub marks: u8,
    /// The card of the permanent that made it: the source of the rider's effect.
    pub source: L::Card,
    /// The permanent that made it, kept only of one with an ability that asks which spells were
    /// cast with its mana ([`marks::ASKED_ABOUT`]), or of mana whose rider links a spell to that
    /// permanent ([`vellum_card::Rider::OfferExileOnResolution`]). Of mana that pays only for one card
    /// ([`AlsoPays::LastExiledWithThis`]), that card in exile instead, or none where there was none.
    pub maker: Option<ObjectRef<L>>,
    /// The text changes that its source had as it made the mana, by the index that names a set
    /// the state keeps ([`State::capture_ability_words`]): [`AS_PRINTED`] unless a text change was
    /// in force then ([`State::mana_words`]).
    pub words: u8,
}

impl<L: Layout> RememberedMana<L> {
    /// Takes from `held` as much as this marker of kept mana marks, or all `held` has, and
    /// marks only that much after. Returns the mana taken.
    pub(crate) fn take_marked(&mut self, held: &mut L::Mana) -> L::Mana {
        let mut taken = L::Mana::default();
        let mut marked = 0;
        while marked < self.chosen_type && !held.is_zero() {
            *held -= L::Mana::ONE;
            taken += L::Mana::ONE;
            marked += 1;
        }
        self.chosen_type = marked;
        taken
    }
}

/// Marks are hashed only where there are any, so mana of a game whose cards ask about no mana's
/// source hashes as it did before mana had them.
impl<L: Layout> std::hash::Hash for RememberedMana<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.color.hash(h);
        self.restriction.hash(h);
        self.chosen_type.hash(h);
        self.source.hash(h);
        if self.marks != 0 {
            self.marks.hash(h);
        }
        if let Some(maker) = self.maker {
            maker.hash(h);
        }
        if self.words != AS_PRINTED {
            self.words.hash(h);
        }
    }
}

/// The value a fixed-capacity queue fills its unused room with, never read.
impl<L: Layout> Default for RememberedMana<L> {
    fn default() -> Self {
        RememberedMana {
            color: ManaColor::Colorless,
            restriction: RestrictionId::default(),
            chosen_type: NONE_CHOSEN,
            marks: 0,
            source: L::Card::default(),
            maker: None,
            words: AS_PRINTED,
        }
    }
}

impl<L: Layout> RememberedMana<L> {
    /// The value a restriction to "the chosen type" reads when the source chose no creature
    /// type: no spell has it.
    pub const NO_TYPE: u8 = NONE_CHOSEN;
}

/// The restriction of mana that `own` restricts, if anything, and that may besides be spent only on
/// casting spells ([`vellum_card::CASTS_SPELLS_ONLY`]): both hold (see CR 106.6), so it casts the
/// spells that `own` accepts and pays for nothing else, and its rider is the same. One value for
/// the program for each restriction, as each is told apart by its address.
///
/// A restriction on which part of a cost the mana pays has no such narrowing and stays as it is
/// ([`AlsoPays::EverythingButGeneric`], [`AlsoPays::CostsWithX`]): no land prints one.
#[cold]
fn spells_only(own: Option<&'static ManaRestriction>) -> &'static ManaRestriction {
    static NARROWED: Mutex<Vec<(&ManaRestriction, &ManaRestriction)>> = Mutex::new(Vec::new());
    let Some(own) = own else {
        return &vellum_card::CASTS_SPELLS_ONLY;
    };
    match own.also {
        AlsoPays::Nothing
        | AlsoPays::Disturb
        | AlsoPays::LastExiledWithThis
        | AlsoPays::CostsWithX
        | AlsoPays::EverythingButGeneric => own,
        AlsoPays::AbilitiesOf(_)
        | AlsoPays::AbilitiesOfSources(_)
        | AlsoPays::AbilitiesOrColorlessCost(_)
        | AlsoPays::EquipAbilities
        | AlsoPays::PowerUp
        | AlsoPays::ClassLevel
        | AlsoPays::CumulativeUpkeep
        | AlsoPays::SpecialActions(_)
        | AlsoPays::Everything => {
            let mut known = NARROWED.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(&(_, narrowed)) = known.iter().find(|&&(of, _)| std::ptr::eq(of, own)) {
                return narrowed;
            }
            let narrowed: &'static ManaRestriction = Box::leak(Box::new(ManaRestriction {
                also: AlsoPays::Nothing,
                ..*own
            }));
            known.push((own, narrowed));
            narrowed
        }
    }
}

/// The mana restrictions the cards of one game name, numbered in order of first appearance. A
/// restriction is the one written at its address, as a rule change is.
///
/// Where a rule lets a player tap other players' lands for mana that only casts spells, that
/// restriction is numbered, and with it each of the others narrowed to spells ([`spells_only`]).
pub(crate) fn number(
    defs: &[&'static CardDef],
    rules: &RuleChanges,
) -> Vec<&'static ManaRestriction> {
    let mut list: Vec<&'static ManaRestriction> = Vec::new();
    let mut name = |restriction: &'static ManaRestriction| {
        if !list.iter().any(|&r| std::ptr::eq(r, restriction)) {
            list.push(restriction);
        }
    };
    let abilities = defs
        .iter()
        .flat_map(|def| def.faces)
        .flat_map(|face| face.abilities.iter().chain(face.grants));
    for ability in abilities {
        ability.spend().into_iter().for_each(&mut name);
        ability.restricted_mana(&mut name);
        (ability
            .changes_mana()
            .and_then(vellum_card::ManaChange::spend))
        .into_iter()
        .for_each(&mut name);
    }
    if !rules.of_kind(RuleKind::TapsOthersLands).is_empty() {
        for own in std::iter::once(None).chain(list.clone().into_iter().map(Some)) {
            let narrowed = spells_only(own);
            if !list.iter().any(|&r| std::ptr::eq(r, narrowed)) {
                list.push(narrowed);
            }
        }
    }
    // Those that may also pay for the abilities of some sources first, so that a payment
    // for an ability can say which accept its source in a bit each of a word (`vellum_rules`'
    // `Paying`), and those that pay for everything but other spells last, so that a payment
    // for no spell asks only the last whether any does.
    list.sort_by_key(|r| match r.also {
        AlsoPays::AbilitiesOf(_)
        | AlsoPays::AbilitiesOfSources(_)
        | AlsoPays::AbilitiesOrColorlessCost(_)
        | AlsoPays::EquipAbilities
        | AlsoPays::PowerUp
        | AlsoPays::ClassLevel
        | AlsoPays::CumulativeUpkeep
        | AlsoPays::SpecialActions(_) => 0,
        AlsoPays::Nothing
        | AlsoPays::Disturb
        | AlsoPays::LastExiledWithThis
        | AlsoPays::CostsWithX => 1,
        AlsoPays::Everything | AlsoPays::EverythingButGeneric => 2,
    });
    assert!(
        list.iter().filter(|r| r.also.pays_abilities()).count() <= 32,
        "a game has at most 32 mana restrictions that pay for abilities"
    );
    assert!(
        list.len() < usize::from(RestrictionId::NONE.0),
        "a game numbers its mana restrictions below the flag and the reserved NONE"
    );
    list
}

impl GameTable {
    /// The mana restriction the game numbered `id`.
    #[inline]
    pub fn restriction(&self, id: RestrictionId) -> &'static ManaRestriction {
        self.restrictions[id.index()]
    }

    /// All mana restrictions named by the game's cards.
    #[inline]
    pub fn restrictions(&self) -> &[&'static ManaRestriction] {
        &self.restrictions
    }

    /// The number of `own` narrowed to casting spells, or of "Spend this mana only to cast spells."
    /// for mana with no restriction of its own, in a game with a rule that lets a player tap other
    /// players' lands ([`RuleKind::TapsOthersLands`]).
    #[cold]
    pub fn spells_only(&self, own: Option<&'static ManaRestriction>) -> RestrictionId {
        self.restriction_id(spells_only(own))
            .expect("numbered with the rule")
    }

    /// The number of `restriction` in the game, if a card of it names it.
    #[inline]
    pub fn restriction_id(&self, restriction: &'static ManaRestriction) -> Option<RestrictionId> {
        let at = (self.restrictions.iter()).position(|&r| std::ptr::eq(r, restriction))?;
        Some(RestrictionId(u8::try_from(at).expect("numbered in a byte")))
    }
}

impl<L: Layout> State<L> {
    /// Adds one mana made by `source` to the player's pool (see CR 106.4: "When an effect
    /// instructs a player to add mana, that mana goes into a player's mana pool."). The entry
    /// keeps the mana's spending restriction (see CR 106.6).
    ///
    /// # Errors
    ///
    /// [`Full`] when the pool holds as many entries as [`Small`] keeps.
    #[inline]
    pub fn add_remembered_mana(
        &mut self,
        player: Seat,
        source: Option<ObjectRef<L>>,
        mana: RememberedMana<L>,
    ) -> Result<Event<L>, Full> {
        debug_assert!(!mana.restriction.kept(), "a restricted mana");
        // Before the markers of kept mana, which stay last ([`crate::Player::remembered_mana`]).
        let pool = &mut self.player_mut(player).remembered;
        let at = restricted_len(pool.as_slice());
        pool.insert(at, mana)?;
        self.unspent_mana_changed();
        Ok(Event::Mana {
            player,
            source,
            color: mana.color,
            amount: L::Mana::ONE,
            restricted: true,
        })
    }

    /// Adds `amount` mana of `color` made by `source` to the player's pool, which they don't
    /// lose as steps and phases end `until` the end of combat or of the turn (see
    /// [CR 702.189a]): "Until end of combat, you don't lose this mana as steps and phases
    /// end." The mana is in the pool's counts, as any mana is, and pays for anything. A marker
    /// entry for each color and duration, flagged [`RestrictionId::KEPT`] and kept after the
    /// pool's restricted entries, says how much of it [`State::empty_mana_pools`] keeps: one
    /// marker marks up to 255 mana, so any number of attackers with firebending fits beside
    /// the pool. The markers of mana kept until end of turn come before the others, so that
    /// spending trims the mana that would be lost sooner first.
    ///
    /// [CR 702.189a]: https://yawgatog.com/resources/magic-rules/#R702189a
    ///
    /// # Errors
    ///
    /// [`Full`] when the markers don't fit beside the pool's entries in [`Small`], or the
    /// amount overflows the pool's count.
    #[cold]
    #[inline(never)]
    pub fn add_kept_mana(
        &mut self,
        player: Seat,
        source: Option<ObjectRef<L>>,
        color: ManaColor,
        amount: u64,
        until: Duration,
    ) -> Result<Event<L>, Full> {
        let restriction = if matches!(until, Duration::EndOfTurn) {
            RestrictionId::KEPT_UNTIL_END_OF_TURN
        } else {
            RestrictionId::KEPT_UNTIL_END_OF_COMBAT
        };
        let mut left = amount;
        let pool = &mut self.player_mut(player).remembered;
        for marker in pool.as_mut_slice() {
            if marker.restriction == restriction && marker.color == color {
                let more = u8::try_from(left).unwrap_or(u8::MAX);
                let more = more.min(u8::MAX - marker.chosen_type);
                marker.chosen_type += more;
                left -= u64::from(more);
            }
        }
        while left > 0 {
            let count = u8::try_from(left).unwrap_or(u8::MAX);
            // A marker has no rider, so nothing reads its source.
            let marker = RememberedMana {
                color,
                restriction,
                chosen_type: count,
                marks: 0,
                source: L::Card::default(),
                maker: None,
                words: AS_PRINTED,
            };
            if restriction == RestrictionId::KEPT_UNTIL_END_OF_TURN {
                let at = marked_len(pool.as_slice());
                pool.insert(at, marker)?;
            } else {
                pool.push(marker)?;
            }
            left -= u64::from(count);
        }
        let amount = L::Mana::try_from_u64(amount).ok_or(Full::here())?;
        self.add_mana(player, source, color, amount)
    }

    /// The words that the restriction and the rider of `mana` are read through: those that its
    /// source had as it made the mana, as printed unless a text change was in force then. A change
    /// to the source's text that begins or ends afterwards does nothing to the mana.
    #[inline]
    pub fn mana_words(&self, mana: &RememberedMana<L>) -> Words {
        self.words_by(None, mana.words)
    }

    /// Spends the mana that remembers at `index` in a player's pool (see CR 106.4), returning it:
    /// the entries after it move up one.
    #[inline]
    pub fn spend_remembered_mana(&mut self, player: Seat, index: usize) -> RememberedMana<L> {
        let spent = self.player_mut(player).remembered.remove(index);
        self.unspent_mana_changed();
        spent
    }
}

/// How many entries of `pool` are mana that remembers: those before the markers, which are last.
#[inline]
pub(crate) fn restricted_len<L: Layout>(pool: &[RememberedMana<L>]) -> usize {
    let mut n = pool.len();
    while n > 0 && pool[n - 1].restriction.kept() {
        n -= 1;
    }
    n
}

/// How many entries of `pool` come before the markers of kept mana: the mana that remembers and
/// the markers of marked mana ([`marks`]).
#[inline]
pub(crate) fn marked_len<L: Layout>(pool: &[RememberedMana<L>]) -> usize {
    let mut n = pool.len();
    while n > 0
        && pool[n - 1].restriction.kept()
        && pool[n - 1].restriction != RestrictionId::MARKED
    {
        n -= 1;
    }
    n
}
