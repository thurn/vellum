//! Players, with the mutators that write them (architecture §4.4; the crate's contract,
//! "Mutators"): one for each thing the rules do to a player. No `&mut` to a player leaves the
//! crate.
//!
//! Implements: CR 810.9 only

use vellum_card::{ManaColor, UnspentMana};

use crate::event::{Event, Recipient};
use crate::fit::{Misfit, fits_number};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number, Queue, Small, Table};
use crate::mana_memory::{Keeps, REMEMBERED_MANA, RememberedMana, RestrictionId};
use crate::object::ObjectRef;
use crate::relayout::number;
use crate::state::State;
use crate::static_ability::Inputs;
use crate::table::GameTable;

/// Where a player is in the London mulligan (see CR 103.5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MulliganStatus {
    /// Yet to declare this round.
    #[default]
    Undeclared,
    /// Declared a mulligan this round, not yet taken.
    WillMulligan,
    /// Kept: the hand is the opening hand.
    Kept,
    /// Declared a free mulligan this round, not yet taken.
    WillFreeMulligan,
    /// Takes an action they may take any time they could mulligan (see CR 103.5b), once they have
    /// put on the bottom the cards they owe for the mulligans they took.
    WillAct,
    /// Yet to declare this round, with the cards for the mulligans they took already on the bottom.
    UndeclaredBottomed,
}

/// Unspent mana, an amount of each [`ManaColor`]
/// (see [CR 106.4](https://yawgatog.com/resources/magic-rules/#R1064)): "When an effect instructs
/// a player to add mana, that mana goes into a player's mana pool."
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ManaPool<L: Layout = Small>([L::Mana; 6]);

impl<L: Layout> ManaPool<L> {
    /// The amounts, indexed as [`ManaColor::ALL`].
    #[inline]
    pub fn amounts(self) -> [L::Mana; 6] {
        self.0
    }

    /// The amounts as bytes, saturating at `u8::MAX`, indexed as [`ManaColor::ALL`].
    #[inline]
    pub fn amounts_u8(self) -> [u8; 6] {
        use crate::layout::UnsignedNumber;
        self.0.map(UnsignedNumber::to_u8_saturating)
    }

    /// Whether every amount in this pool fits layout `M`.
    pub(crate) fn fits<M: Layout>(self) -> Result<(), Misfit> {
        for amount in self.0 {
            fits_number::<M::Mana>("unspent mana", amount.to_i64())?;
        }
        Ok(())
    }

    /// This pool in layout `M`.
    pub(crate) fn relayout<M: Layout>(self) -> ManaPool<M> {
        ManaPool(self.0.map(number))
    }
}

impl<L: Layout> std::ops::Index<ManaColor> for ManaPool<L> {
    type Output = L::Mana;
    #[inline]
    fn index(&self, color: ManaColor) -> &L::Mana {
        &self.0[color.index()]
    }
}

impl<L: Layout> std::ops::IndexMut<ManaColor> for ManaPool<L> {
    #[inline]
    fn index_mut(&mut self, color: ManaColor) -> &mut L::Mana {
        &mut self.0[color.index()]
    }
}

/// One player (architecture §4.4).
///
/// Written only by [`State`]'s mutators: nothing outside the crate reaches one to write. The
/// fields are `pub(crate)`: other crates read them through the getters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player<L: Layout = Small> {
    pub(crate) life: L::Life,
    /// Unspent mana.
    pub(crate) mana: ManaPool<L>,
    /// Unspent mana that remembers what it may be spent on ([`crate::mana_memory`]), oldest
    /// first: none in a game whose cards make none.
    pub(crate) remembered: L::Queue<RememberedMana<L>, REMEMBERED_MANA>,
    pub(crate) lands_played: u8,
    /// Attempted to draw from an empty library since state-based actions were last checked
    /// (see CR 704.5b).
    pub(crate) drew_from_empty: bool,
    pub(crate) mulligans: u8,
    pub(crate) mulligan: MulliganStatus,
    /// Cards still to put on the bottom of the hand just kept, one per mulligan taken.
    pub(crate) to_bottom: u8,
    /// The emblems the player has, as game indices
    /// (see [CR 114.1](https://yawgatog.com/resources/magic-rules/#R1141)): "An emblem is a
    /// marker used to represent an object that has one or more abilities, but usually no
    /// other characteristics."
    pub(crate) emblems: L::Queue<L::Card, 4>,
}

impl Copy for Player<Small> {}

impl<L: Layout> Player<L> {
    /// The entry of a seat nobody sits in ([`crate::Layout::PerPlayer`]): no life, no mana, no
    /// emblems. Nothing reads it, since no player is in that seat ([`State::players`]).
    pub(crate) fn unseated() -> Self {
        Player {
            life: L::Life::ZERO,
            mana: ManaPool::default(),
            remembered: Default::default(),
            lands_played: 0,
            drew_from_empty: false,
            mulligans: 0,
            mulligan: MulliganStatus::Undeclared,
            to_bottom: 0,
            emblems: Default::default(),
        }
    }
}

/// The fields in declaration order, as a derived `Hash` feeds them, with the mana that
/// remembers fed only when there is some: a game whose cards make none hashes as it did
/// before pools could hold it, so the state hashes its tests pin stay.
impl<L: Layout> std::hash::Hash for Player<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        let Player {
            life,
            mana,
            remembered,
            lands_played,
            drew_from_empty,
            mulligans,
            mulligan,
            to_bottom,
            emblems,
        } = self;
        life.hash(h);
        mana.hash(h);
        lands_played.hash(h);
        drew_from_empty.hash(h);
        mulligans.hash(h);
        mulligan.hash(h);
        to_bottom.hash(h);
        emblems.hash(h);
        if !remembered.is_empty() {
            remembered.as_slice().hash(h);
        }
    }
}

impl<L: Layout> Player<L> {
    /// The life total (see [CR 119.1](https://yawgatog.com/resources/magic-rules/#R1191)): "Each
    /// player begins the game with a starting life total of 20."
    #[inline]
    pub fn life(&self) -> L::Life {
        self.life
    }

    /// The unspent mana in the player's mana pool (see CR 106.4).
    #[inline]
    pub fn mana(&self) -> ManaPool<L> {
        self.mana
    }

    /// The unspent mana that remembers what it may be spent on, oldest first (see CR 106.6).
    /// The markers of kept mana ([`Player::kept_mana`]) are not among it:
    /// that mana is in the pool's counts ([`Player::mana`]).
    #[inline]
    pub fn remembered_mana(&self) -> &[RememberedMana<L>] {
        let all = self.remembered.as_slice();
        &all[..crate::mana_memory::restricted_len(all)]
    }

    /// Empties the player's pool as `rules` say ([`State::empty_mana_pools_under`]).
    fn empty_mana_pool_under(&mut self, keeps: Keeps, rules: UnspentMana) -> Result<(), Full> {
        let p = self;
        let mut held = p.mana;
        let mut after = ManaPool::<L>::default();
        // The markers of kept mana last only as long as they say, and say nothing about
        // mana another effect keeps.
        for m in p.remembered.as_mut_slice() {
            if m.restriction.lasts(keeps) {
                let color = m.color;
                after[color] += m.take_marked(&mut held[color]);
            }
        }
        p.remembered.retain(|m| {
            !m.restriction.kept()
                || m.restriction == RestrictionId::MARKED
                || m.restriction.lasts(keeps) && m.chosen_type > 0
        });
        if !p.marked_mana().is_empty() {
            p.mark_after_step(held, |color| rules.after(color))?;
        }
        for color in ManaColor::ALL {
            if let Some(becomes) = rules.after(color) {
                after[becomes] = after[becomes]
                    .checked_add(held[color])
                    .ok_or(Full::here())?;
            }
        }
        p.remembered.retain(|m| {
            m.restriction.kept() || m.restriction.stays(keeps) || rules.after(m.color).is_some()
        });
        for m in p.remembered.as_mut_slice() {
            if !m.restriction.kept()
                && !m.restriction.stays(keeps)
                && let Some(becomes) = rules.after(m.color)
            {
                m.color = becomes;
                // "Until end of turn" may have ended, and only the rule keeps it now.
                if !keeps.turn {
                    m.restriction = m.restriction.unkept();
                }
            }
        }
        p.mana = after;
        Ok(())
    }

    /// How much unspent mana the player has, of every kind, whatever restricts it (see CR
    /// 106.4): "it can stay in the player's mana pool as unspent mana."
    pub fn unspent_mana(&self) -> i64 {
        let restricted = i64::try_from(self.remembered_mana().len()).unwrap_or(i64::MAX);
        (self.mana.amounts().into_iter())
            .map(crate::layout::Number::to_i64)
            .fold(restricted, i64::saturating_add)
    }

    /// How much unspent mana of `color` the player has, whatever restricts it (see CR 106.4). The
    /// markers of kept mana ([`Player::kept_mana`]) are of mana the pool counts already.
    pub fn unspent_mana_of(&self, color: ManaColor) -> i64 {
        let restricted = (self.remembered_mana().iter()).filter(|mana| mana.color == color);
        let restricted = i64::try_from(restricted.count()).unwrap_or(i64::MAX);
        self.mana[color].to_i64().saturating_add(restricted)
    }

    /// The markers of the pool's mana that the player doesn't lose as steps and phases end
    /// until the end of combat or of the turn ([`State::add_kept_mana`]).
    #[inline]
    pub fn kept_mana(&self) -> &[RememberedMana<L>] {
        let all = self.remembered.as_slice();
        &all[crate::mana_memory::marked_len(all)..]
    }

    /// The lands the player has played this turn
    /// (see [CR 305.2](https://yawgatog.com/resources/magic-rules/#R3052)): "A player can
    /// normally play one land during their turn".
    #[inline]
    pub fn lands_played(&self) -> u8 {
        self.lands_played
    }

    /// Whether the player attempted to draw from an empty library since state-based actions
    /// were last checked (see [CR 704.5b](https://yawgatog.com/resources/magic-rules/#R7045b)):
    /// "If a player attempted to draw a card from a library with no cards in it since the
    /// last time state-based actions were checked, that player loses the game."
    #[inline]
    pub fn drew_from_empty(&self) -> bool {
        self.drew_from_empty
    }

    /// The mulligans the player has taken (see CR 103.5).
    #[inline]
    pub fn mulligans(&self) -> u8 {
        self.mulligans
    }

    /// Where the player is in the mulligan process (see CR 103.5).
    #[inline]
    pub fn mulligan(&self) -> MulliganStatus {
        self.mulligan
    }

    /// The cards the player has still to put on the bottom of their library from the hand
    /// they kept (see CR 103.5).
    #[inline]
    pub fn to_bottom(&self) -> u8 {
        self.to_bottom
    }

    /// The emblems the player has, as game indices, oldest first
    /// (see [CR 114.1](https://yawgatog.com/resources/magic-rules/#R1141)).
    #[inline]
    pub fn emblems(&self) -> &[L::Card] {
        self.emblems.as_slice()
    }
}

impl<L: Layout> State<L> {
    /// The one way to a player to write, which never leaves the crate.
    #[inline]
    pub(crate) fn player_mut(&mut self, player: Seat) -> &mut Player<L> {
        &mut self.players[player.index()]
    }

    /// An attempt to draw from an empty library counts only until this check, even if
    /// the player cannot lose (see [CR 704.5b]): "since the last time state-based actions
    /// were checked".
    ///
    /// [CR 704.5b]: https://yawgatog.com/resources/magic-rules/#R7045b
    pub fn clear_empty_draw(&mut self, player: Seat) {
        self.player_mut(player).drew_from_empty = false;
    }

    /// A player gains life (see [CR 119.3](https://yawgatog.com/resources/magic-rules/#R1193)):
    /// "If an effect causes a player to gain life or lose life, that player's life total is
    /// adjusted accordingly." [`Full`] if the life total would overflow [`Layout::Life`].
    #[inline]
    pub fn gain_life(&mut self, player: Seat, amount: L::Life) -> Result<Event<L>, Full> {
        debug_assert!(amount >= L::Life::ZERO);
        let life = &mut self.player_mut(player).life;
        *life = life.checked_add(amount).ok_or(Full::here())?;
        self.life_changed(player);
        Ok(Event::LifeGain { player, amount })
    }

    /// Follows every change of the life total of `player`: gives their new total to the teammates
    /// who share it, and marks the layer results stale while a static ability on the battlefield
    /// compares a life total ([`Inputs::LIFE`]).
    #[inline]
    pub(crate) fn life_changed(&mut self, player: Seat) {
        if self.shares_totals() {
            self.share_life(player);
        }
        if self.layer_inputs.contains(Inputs::LIFE) {
            self.flags.derived_dirty = true;
        }
    }

    /// Every teammate's record holds the team's one life total, so whoever reads a player's life
    /// reads the team's ([CR 810.9]): "Damage, loss of life, and gaining life happen to each
    /// player individually. The result is applied to the team's shared life total." The event still
    /// names the one player it happened to.
    ///
    /// [CR 810.9]: https://yawgatog.com/resources/magic-rules/#R8109
    #[cold]
    #[inline(never)]
    fn share_life(&mut self, player: Seat) {
        let life = self.player(player).life;
        for teammate in self.teammates_of(player).in_seat_order() {
            self.player_mut(teammate).life = life;
        }
    }

    /// Whether `player` has the life to pay `amount`
    /// (see [CR 119.4](https://yawgatog.com/resources/magic-rules/#R1194)): "If a cost or effect
    /// allows a player to pay an amount of life greater than 0, the player may do so only if
    /// their life total is greater than or equal to the amount of the payment." And
    /// (see [CR 119.4b](https://yawgatog.com/resources/magic-rules/#R1194b)): "Players can always
    /// pay 0 life, no matter what their (or their team's) life total is, and even if an effect
    /// says players can't pay life." This is only half of whether life can be paid: an effect can
    /// also stop a player's life total from changing, which the kernel can't see. Rules code asks
    /// `vellum_rules::game::life::can_pay`, which asks both.
    #[inline]
    #[must_use]
    pub fn has_life_to_pay(&self, player: Seat, amount: u8) -> bool {
        amount == 0 || self.player(player).life() >= L::Life::from(amount)
    }

    /// A player loses life (see CR 119.3), as one who pays life does
    /// (see [CR 119.4](https://yawgatog.com/resources/magic-rules/#R1194)). [`Full`] if the life
    /// total would underflow [`Layout::Life`].
    #[inline]
    pub fn lose_life(&mut self, player: Seat, amount: L::Life) -> Result<Event<L>, Full> {
        debug_assert!(amount >= L::Life::ZERO);
        let life = &mut self.player_mut(player).life;
        *life = life.checked_sub(amount).ok_or(Full::here())?;
        self.life_changed(player);
        Ok(Event::LifeLoss { player, amount })
    }

    /// Deals damage to a player
    /// (see [CR 120.3a](https://yawgatog.com/resources/magic-rules/#R1203a)): "Damage dealt to a
    /// player by a source without infect causes that player to lose that much life."
    /// [`State::mark_damage`] is the same for a permanent. With `loses_life` false the damage is
    /// dealt and the life total stays, as for a player whose life total can't change: the damage
    /// still has its other results, such as lifelink's gain. [`Full`] if the life total would
    /// underflow [`Layout::Life`].
    #[inline]
    pub fn damage_player(
        &mut self,
        source: ObjectRef<L>,
        player: Seat,
        amount: L::Count,
        combat: bool,
        life_lost: L::Count,
    ) -> Result<Event<L>, Full> {
        if !life_lost.is_zero() {
            let life = &mut self.player_mut(player).life;
            *life = life
                .checked_sub(life_lost.to_layout().ok_or(Full::here())?)
                .ok_or(Full::here())?;
            self.life_changed(player);
        }
        Ok(Event::Damage {
            source,
            to: Recipient::Player(player),
            amount,
            excess: L::Count::ZERO,
            combat,
            dealers: crate::event::Dealers::ONE,
        })
    }

    /// Adds mana to a player's mana pool, from `source` if an object produced it
    /// (see [CR 106.4](https://yawgatog.com/resources/magic-rules/#R1064)): "When an effect
    /// instructs a player to add mana, that mana goes into a player's mana pool." [`Full`] if
    /// the pool's amount for `color` would overflow [`Layout::Mana`].
    #[inline]
    pub fn add_mana(
        &mut self,
        player: Seat,
        source: Option<ObjectRef<L>>,
        color: ManaColor,
        amount: L::Mana,
    ) -> Result<Event<L>, Full> {
        let pool = &mut self.player_mut(player).mana[color];
        *pool = pool.checked_add(amount).ok_or(Full::here())?;
        self.unspent_mana_changed();
        Ok(Event::Mana {
            player,
            source,
            color,
            amount,
            restricted: false,
        })
    }

    /// Spends mana a player's pool holds
    /// (see [CR 106.4](https://yawgatog.com/resources/magic-rules/#R1064)): "From there, it can
    /// be used to pay costs immediately, or it can stay in the player's mana pool as unspent
    /// mana."
    #[inline]
    pub fn spend_mana(&mut self, player: Seat, color: ManaColor, amount: L::Mana) {
        let pool = &mut self.player_mut(player).mana[color];
        let take = amount;
        debug_assert!(*pool >= take, "spending mana the pool lacks");
        *pool -= take;
        self.unspent_mana_changed();
        let p = self.player_mut(player);
        if (p.remembered.as_slice().last()).is_some_and(|m| m.restriction.kept()) {
            drop_spent_markers(p, color);
        }
    }

    /// Empties every player's mana pool
    /// (see [CR 500.5](https://yawgatog.com/resources/magic-rules/#R5005)): "As a step or phase
    /// ends ... any unspent mana left in a player's mana pool empties."
    ///
    /// Each player keeps the kept mana that `keeps` says stays as this step ends
    /// (see [CR 702.189a](https://yawgatog.com/resources/magic-rules/#R702189a)): "Until end of
    /// combat, you don't lose this mana as steps and phases end." Mana is mana of its kind
    /// however it was made, so of each kind the pool keeps as much as it has markers of
    /// ([`Player::kept_mana`]), up to what it holds: a player who spent some of that kind spent
    /// the mana they were about to lose first.
    #[inline]
    pub fn empty_mana_pools(&mut self, keeps: Keeps) {
        self.unspent_mana_changed();
        for p in self.players.as_mut_slice() {
            if keeps != Keeps::default() && !p.remembered.is_empty() {
                keep_marked_mana(p, keeps);
            } else {
                p.mana = ManaPool::default();
                p.remembered.clear();
            }
        }
    }

    /// [`State::empty_mana_pools`] in a game where an effect changes what happens to the mana a
    /// player would lose: `rules` says it for each player. Mana of a kind the player doesn't
    /// lose stays, and mana that becomes another kind instead of being lost stays as that
    /// kind (see [CR 614.1a]): "Effects that use the word "instead" are replacement effects."
    /// Mana that remembers what it may be spent on still does after its color changes. Kept mana
    /// that lasts past this step isn't lost, so nothing replaces it, whether it is restricted or
    /// not.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    ///
    /// # Errors
    ///
    /// [`Full`] when the pool's amount for a kind that mana becomes would overflow
    /// [`Layout::Mana`].
    #[cold]
    #[inline(never)]
    pub fn empty_mana_pools_under(
        &mut self,
        keeps: Keeps,
        rules: impl Fn(Seat) -> UnspentMana,
    ) -> Result<(), Full> {
        self.unspent_mana_changed();
        for (seat, p) in Seat::ALL.into_iter().zip(self.players.as_mut_slice()) {
            p.empty_mana_pool_under(keeps, rules(seat))?;
        }
        Ok(())
    }

    /// [`State::empty_mana_pools_under`] for `player` alone, as an effect says that they lose their
    /// unspent mana.
    ///
    /// # Errors
    ///
    /// [`Full`] when the pool's amount for a kind that mana becomes would overflow
    /// [`Layout::Mana`].
    #[cold]
    #[inline(never)]
    pub fn lose_unspent_mana_under(
        &mut self,
        player: Seat,
        rules: UnspentMana,
    ) -> Result<(), Full> {
        self.unspent_mana_changed();
        self.player_mut(player)
            .empty_mana_pool_under(Keeps::default(), rules)
    }

    /// `player` loses all their unspent mana to an effect that says so, as they do when their pool
    /// "empties at the end of each step and phase" (see [CR 106.4]). No step or phase ends here,
    /// so mana kept as those end is lost too.
    ///
    /// [CR 106.4]: https://yawgatog.com/resources/magic-rules/#R1064
    #[cold]
    #[inline(never)]
    pub fn lose_unspent_mana(&mut self, player: Seat) {
        self.unspent_mana_changed();
        let p = self.player_mut(player);
        p.mana = ManaPool::default();
        p.remembered.clear();
    }

    /// Marks the layer results stale while a static ability on the battlefield compares how
    /// much unspent mana a player has ([`Inputs::UNSPENT_MANA`]).
    #[inline]
    pub(crate) fn unspent_mana_changed(&mut self) {
        if self.layer_inputs.contains(Inputs::UNSPENT_MANA) {
            self.flags.derived_dirty = true;
        }
    }

    /// Counts a land a player played this turn
    /// (see [CR 305.2](https://yawgatog.com/resources/magic-rules/#R3052)): "A player can
    /// normally play one land during their turn". [`State::begin_turn`] begins the count
    /// again.
    #[inline]
    pub fn count_land_played(&mut self, player: Seat) {
        self.player_mut(player).lands_played += 1;
    }

    /// A player declares that they will take a mulligan
    /// (see [CR 103.5](https://yawgatog.com/resources/magic-rules/#R1035)): "First, the starting
    /// player declares whether they will take a mulligan."
    #[inline]
    pub fn declare_mulligan(&mut self, player: Seat) {
        self.player_mut(player).mulligan = MulliganStatus::WillMulligan;
    }

    /// A player declares that they will take a free mulligan this round, which redraws without
    /// counting against their opening hand size (`Format::shared_deck()`).
    #[inline]
    pub fn declare_free_mulligan(&mut self, player: Seat) {
        self.player_mut(player).mulligan = MulliganStatus::WillFreeMulligan;
    }

    /// A player keeps their hand, with `to_bottom` of its cards still to put on the bottom of
    /// their library (see [CR 103.5](https://yawgatog.com/resources/magic-rules/#R1035)): "Once a
    /// player chooses not to take a mulligan, the remaining cards become that player's
    /// opening hand".
    #[inline]
    pub fn keep_hand(&mut self, player: Seat, to_bottom: u8) {
        let p = self.player_mut(player);
        p.mulligan = MulliganStatus::Kept;
        p.to_bottom = to_bottom;
    }

    /// A player has put one of the cards they owe on the bottom of their library (see CR 103.5).
    #[inline]
    pub fn count_bottomed(&mut self, player: Seat) {
        self.player_mut(player).to_bottom -= 1;
    }

    /// A player has taken the mulligan they declared, and is to declare again
    /// (see [CR 103.5](https://yawgatog.com/resources/magic-rules/#R1035)): "This process is then
    /// repeated until no player takes a mulligan."
    #[inline]
    pub fn count_mulligan(&mut self, player: Seat) {
        let p = self.player_mut(player);
        p.mulligans += 1;
        p.mulligan = MulliganStatus::Undeclared;
    }

    /// The mulligans `player` has taken that count toward the cards they put on the bottom and
    /// toward how many they may take: all of them in a game of two, and all but the first in a
    /// game that began with more than two players, whatever its format.
    ///
    /// See [CR 800.6](https://yawgatog.com/resources/magic-rules/#R8006): "In a multiplayer game,
    /// the first mulligan a player takes doesn’t count toward the number of cards that player
    /// will put on the bottom of their library or the number of mulligans that player may take.
    /// Subsequent mulligans are counted toward these numbers as normal."
    #[inline]
    pub fn counted_mulligans(&self, player: Seat) -> u8 {
        let taken = self.player(player).mulligans;
        if self.starting_player_count() > 2 {
            taken.saturating_sub(1)
        } else {
            taken
        }
    }

    /// A player has taken the free mulligan they declared, and is to declare again without
    /// incrementing their mulligan count (`Format::shared_deck()`).
    #[inline]
    pub fn finish_free_mulligan(&mut self, player: Seat) {
        self.player_mut(player).mulligan = MulliganStatus::Undeclared;
    }

    /// A player chooses an action they may take any time they could mulligan. They first put
    /// `to_bottom` cards on the bottom of their library: those of the mulligans they took, which
    /// the rules have them do before they declare again (see [CR 103.5]).
    ///
    /// [CR 103.5]: https://yawgatog.com/resources/magic-rules/#R1035
    pub fn act_before_declaring(&mut self, player: Seat, to_bottom: u8) {
        let p = self.player_mut(player);
        p.mulligan = MulliganStatus::WillAct;
        p.to_bottom = to_bottom;
    }

    /// A player who took an action instead of declaring is to declare again, with no more cards to
    /// put on the bottom for the mulligans taken so far
    /// (see [CR 103.5b](https://yawgatog.com/resources/magic-rules/#R1035b)): "If the player
    /// performs the action, they then declare whether they will take a mulligan."
    pub fn declare_again(&mut self, player: Seat) {
        self.player_mut(player).mulligan = MulliganStatus::UndeclaredBottomed;
    }

    /// The cards `player` would put on the bottom of their library if they kept the hand they
    /// have: one for each counted mulligan ([`State::counted_mulligans`]), unless they already have.
    pub fn owed_to_bottom(&self, player: Seat) -> u8 {
        if self.player(player).mulligan == MulliganStatus::UndeclaredBottomed {
            0
        } else {
            self.counted_mulligans(player)
        }
    }

    /// How many times the Ring has tempted `player`, up to four: the level of their Ring
    /// emblem (see CR 701.54c), or 0 if the Ring never tempted them.
    #[inline]
    pub fn ring_level(&self, t: &GameTable, player: Seat) -> u8 {
        (self.player(player).emblems.as_slice().iter())
            .find_map(|&card| t.ring_level_of(card))
            .unwrap_or(0)
    }
}

/// [`State::empty_mana_pools`] of one player's pool that holds entries, keeping the mana that
/// `keeps` says stays: of each kind, as many of the markers that last as the pool holds mana of
/// it, and that mana, and each restricted mana that is itself kept.
#[cold]
#[inline(never)]
fn keep_marked_mana<L: Layout>(p: &mut Player<L>, keeps: Keeps) {
    let mut held = p.mana;
    let mut kept = ManaPool::<L>::default();
    for m in p.remembered.as_mut_slice() {
        if m.restriction.lasts(keeps) {
            let color = m.color;
            kept[color] += m.take_marked(&mut held[color]);
        }
    }
    let marked = !p.marked_mana().is_empty();
    p.remembered.retain(|m| {
        m.restriction == RestrictionId::MARKED
            || m.restriction.stays(keeps)
            || m.restriction.lasts(keeps) && m.chosen_type > 0
    });
    p.mana = kept;
    if marked {
        p.mark_after_step(held, |_| None)
            .expect("no more markers than before");
    }
}

/// After a player spends mana of `color`, drops the markers of kept mana of that kind beyond
/// what the pool still holds, so mana added later in the step is not kept in its place (see
/// [CR 702.189a](https://yawgatog.com/resources/magic-rules/#R702189a)): "Until end of
/// combat, you don't lose this mana as steps and phases end." Only "this mana" is kept.
#[cold]
#[inline(never)]
fn drop_spent_markers<L: Layout>(p: &mut Player<L>, color: ManaColor) {
    let mut room = p.mana[color];
    for m in p.remembered.as_mut_slice() {
        if m.restriction != RestrictionId::MARKED && m.restriction.kept() && m.color == color {
            let _ = m.take_marked(&mut room);
        }
    }
    p.unmark_spent(color);
    p.remembered
        .retain(|m| !m.restriction.kept() || m.chosen_type > 0);
}
