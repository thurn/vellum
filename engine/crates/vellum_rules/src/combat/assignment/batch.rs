//! The batch of combat damage that one player's creatures dealt to one player or one battle, which
//! an ability that triggers "whenever one or more creatures deal combat damage to a player" or "to
//! a player or battle" sees once.
//!
//! Implements: none. The combat damage module declares the rule of dealing it at once.

use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::Types;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, PerPlayer, Queue, Table};
use crate::replacement::event::{Recipient, Sink};
use crate::stack::trigger::damage::battle_protector;
use crate::stack::trigger::{self, CombatAmount};
use crate::state::{ObjectRef, State};
use crate::table::{Capability, GameTable};

/// The creatures that dealt combat damage in a step, by the player or the battle they dealt it to.
pub(super) struct Batches<L: Layout> {
    players: PerPlayer<L, Bitboard<L::Slot>>,
    /// The battles on the battlefield as the damage began, which a creature dealt damage is not
    /// one of. Empty in a game with no battle among its cards.
    battles: Bitboard<L::Slot>,
    /// The battles dealt damage, each once, in the order first dealt, with the creatures that
    /// dealt it. None until one is dealt some, so that a combat on players alone keeps nothing
    /// for them. A game with more of them at once than `Small` holds goes on in `Large`.
    dealt: Option<Battles<L>>,
    /// Combat damage dealt by each source to each player or battle in this step, kept only when
    /// `note` is called (a game with a `CombatDamageBatch` listener). Match the capacity
    /// of combat assignments in `Small`. If redirection splits damage into more entries,
    /// the game continues in `Large`.
    amounts: L::Queue<CombatAmount<L>, 128>,
}

type Battles<L> = <L as Layout>::Queue<(ObjectRef<L>, Bitboard<<L as Layout>::Slot>), 8>;

impl<L: Layout> Batches<L> {
    /// Before the damage is dealt, in a game where `batches` says a card listens for the batches.
    #[inline]
    pub(super) fn new(s: &State<L>, t: &GameTable, batches: bool) -> Self {
        Batches {
            players: Table::filled(Bitboard::EMPTY),
            battles: if batches && t.can(Capability::Battles) {
                battles(s)
            } else {
                Bitboard::EMPTY
            },
            dealt: None,
            amounts: Default::default(),
        }
    }

    /// Notes that `source` dealt `amount` combat damage to `to`.
    #[inline]
    pub(super) fn note(
        &mut self,
        source: ObjectRef<L>,
        to: Recipient<L>,
        amount: L::Count,
    ) -> Result<(), Full> {
        match to {
            Recipient::Player(player) => {
                self.players[player.index()].insert(source.slot);
                self.note_amount(to, source.slot, amount)
            }
            Recipient::Permanent(object) if self.battles.contains(object.slot) => {
                self.note_battle(source, object)?;
                self.note_amount(to, source.slot, amount)
            }
            Recipient::Permanent(_) => Ok(()),
        }
    }

    #[cold]
    #[inline(never)]
    fn note_amount(
        &mut self,
        to: Recipient<L>,
        slot: L::Slot,
        amount: L::Count,
    ) -> Result<(), Full> {
        if let Some(entry) = self
            .amounts
            .as_mut_slice()
            .iter_mut()
            .find(|entry| entry.to == Some(to) && entry.source == slot)
        {
            entry.amount = entry
                .amount
                .to_i64()
                .checked_add(amount.to_i64())
                .and_then(L::Count::try_from_i64)
                .ok_or_else(Full::here)?;
            return Ok(());
        }
        self.amounts.push(CombatAmount {
            to: Some(to),
            source: slot,
            amount,
        })
    }

    #[cold]
    #[inline(never)]
    fn note_battle(&mut self, source: ObjectRef<L>, object: ObjectRef<L>) -> Result<(), Full> {
        let dealt = self.dealt.get_or_insert_with(Default::default);
        if let Some((_, sources)) =
            (dealt.as_mut_slice().iter_mut()).find(|(battle, _)| *battle == object)
        {
            sources.insert(source.slot);
            return Ok(());
        }
        dealt.push((object, Bitboard::single(source.slot)))
    }
}

#[cold]
#[inline(never)]
fn battles<L: Layout>(s: &State<L>) -> Bitboard<L::Slot> {
    (s.battlefield().iter().copied())
        .filter(|&slot| s.derived(slot).types.contains(Types::BATTLE))
        .collect()
}

/// After the combat damage of a step is dealt, offers each batch to the triggers: the
/// creatures of one controller that dealt combat damage to one player or one battle, as `dealt`
/// has noted them (see CR 510.2: "all combat damage that's been assigned is dealt
/// simultaneously"). In seat order of the player dealt damage, then the battles in the order first
/// dealt damage, and for each in seat order of the controller, the order the events of one
/// happening are written in.
/// Only trigger matching reads the events, so the sink never sees them.
#[cold]
#[inline(never)]
pub(super) fn announce<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    dealt: &Batches<L>,
) -> Result<(), Full> {
    // A controller is read from the layer results, which the damage may have left stale.
    layers::refresh(s, t, sink)?;
    for player in s.players().in_seat_order() {
        announce_to(
            s,
            t,
            (player, false),
            dealt.players[player.index()],
            Recipient::Player(player),
            dealt.amounts.as_slice(),
        )?;
    }
    let mut all_player_sources = Bitboard::EMPTY;
    for player in s.players().in_seat_order() {
        all_player_sources |= dealt.players[player.index()];
    }
    if !all_player_sources.is_empty() {
        trigger::match_combat_damage_players_together(
            s,
            t,
            all_player_sources,
            &dealt.players,
            dealt.amounts.as_slice(),
        )?;
    }
    for &(battle, sources) in dealt.dealt.iter().flat_map(|battles| battles.iter()) {
        if let Some(protector) = battle_protector(s, battle) {
            announce_to(
                s,
                t,
                (protector, true),
                sources,
                Recipient::Permanent(battle),
                dealt.amounts.as_slice(),
            )?;
        }
    }
    Ok(())
}

/// Offers the batches of `sources`, one for each controller among them, that were dealt to the
/// player, or with `battle` to a battle that player protects.
fn announce_to<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (player, battle): (Seat, bool),
    sources: Bitboard<L::Slot>,
    recipient: Recipient<L>,
    all_amounts: &[CombatAmount<L>],
) -> Result<(), Full> {
    if sources.is_empty() {
        return Ok(());
    }
    for controller in s.players().in_seat_order() {
        let theirs = sources.filter(|slot| controlled_by(s, slot, controller));
        if theirs.is_empty() {
            continue;
        }
        trigger::match_combat_damage_batch(
            s,
            t,
            (controller, player, battle),
            theirs,
            recipient,
            all_amounts,
        )?;
    }
    Ok(())
}

/// Whether `controller` controls the creature in `slot`, or controlled it last if it has
/// left the battlefield since it dealt the damage.
fn controlled_by<L: Layout>(s: &State<L>, slot: L::Slot, controller: Seat) -> bool {
    s.controller_or_owner(slot) == Some(controller)
}
