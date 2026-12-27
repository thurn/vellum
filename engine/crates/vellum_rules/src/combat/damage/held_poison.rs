//! The poison counters of a combat damage step, given once all of its damage is dealt.
//!
//! Implements: none. The damage module declares the infect and toxic rules.
//!
//! Combat damage is dealt all at once (see CR 510.2), so the poison counters that one creature's
//! damage gives are no reason for another's to have lifelink in the same step: with Skrelv's Hive
//! on the battlefield, two creatures with toxic 1 that hit a player with two poison counters had
//! no lifelink as they dealt their damage. Only a game with a static ability that compares a
//! player's counters ([`Capability::LayersReadPlayerCounters`]) can tell, so only such a game
//! holds them.

use vellum_kernel::Number as _;

use super::{Recipient, deals_counters, source_abilities, tokens_dealing, tokens_of, toxic_total};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{CounterKind, ObjectRef, State};
use crate::table::{Capability, GameTable};
use crate::zones::counters::give_player_counters;

/// What one creature's combat damage to a player gives besides, read before any is dealt.
struct Source<L: Layout> {
    creature: ObjectRef<L>,
    controller: Seat,
    /// The total toxic value of the creature, or of each token of a stack.
    toxic: u64,
    /// How many creatures it is, more than 1 for a stack of tokens.
    tokens: u64,
    infect: bool,
}

/// The poison counters to give once the step's damage is dealt.
pub(crate) struct HeldPoison<L: Layout> {
    sources: Vec<Source<L>>,
    /// Seats for which damage is dealt as though its source had infect, read before any is dealt.
    infect_players: u8,
    /// Who gets counters, from whom and how many, in the order the damage was dealt.
    counters: Vec<(Seat, Seat, L::Count)>,
}

/// Whether the poison counters of combat damage wait until all of it is dealt.
#[inline]
pub(super) fn holds(t: &GameTable) -> bool {
    t.can(Capability::LayersReadPlayerCounters)
}

/// Whether the counters that damage to `to` is dealt as are poison counters that wait.
#[inline]
pub(super) fn waits<L: Layout>(t: &GameTable, combat: bool, to: Recipient<L>) -> bool {
    combat && matches!(to, Recipient::Player(_)) && holds(t)
}

impl<L: Layout> HeldPoison<L> {
    /// What the creatures about to deal damage, `sources`, would give, in a game that holds it.
    #[inline]
    pub(crate) fn before(
        s: &State<L>,
        t: &GameTable,
        sources: impl Iterator<Item = ObjectRef<L>>,
    ) -> Option<Self> {
        holds(t).then(|| Self {
            sources: sources
                .map(|source| {
                    let (keywords, _) = source_abilities(s, t, source);
                    Source {
                        creature: source,
                        controller: super::as_counters::source_controller(s, source),
                        toxic: toxic_total(s, t, source),
                        tokens: tokens_of(s, source),
                        infect: deals_counters(keywords)
                            && keywords.contains(vellum_card::Keywords::INFECT),
                    }
                })
                .collect(),
            infect_players: super::as_counters::players_under_now(
                s,
                t,
                vellum_card::PlayerRules::DAMAGE_AS_INFECT,
            ),
            counters: Vec::new(),
        })
    }

    /// Keeps what `source` gives for the `amount` damage it has dealt to `to`.
    pub(crate) fn note(
        &mut self,
        source: ObjectRef<L>,
        to: Recipient<L>,
        amount: L::Count,
    ) -> Result<(), Full> {
        let Recipient::Player(player) = to else {
            return Ok(());
        };
        let Some(from) = self.sources.iter().find(|from| from.creature == source) else {
            return Ok(());
        };
        if amount.is_zero() {
            return Ok(());
        }
        if from.infect || (self.infect_players & (1 << player.index()) != 0) {
            self.counters.push((player, from.controller, amount));
        }
        if from.toxic != 0 {
            let tokens = tokens_dealing::<L>(from.tokens, amount);
            let toxic =
                L::Count::try_from_u64(from.toxic.saturating_mul(tokens)).ok_or(Full::here())?;
            self.counters.push((player, from.controller, toxic));
        }
        Ok(())
    }

    /// Gives the counters kept.
    pub(crate) fn give(self, game: &mut Game<'_, L>) -> Result<(), Full> {
        for (player, by, count) in self.counters {
            give_player_counters(game, player, by, CounterKind::Poison, count)?;
        }
        Ok(())
    }
}
