//! What a game's record keeps beyond who won: how each seat's turns went, how the game ended
//! and what each agent's prover did. [`Tally`] reads them from the events and decisions the
//! game loop already sees, and [`GameStats`] is what it keeps, in the seats of the game.

use serde::{Deserialize, Serialize};
use vellum_engine::card::{Behavior, CardDef};
use vellum_engine::event::{Event, Reason};
use vellum_engine::state::{CounterKind, StackItem};
use vellum_engine::{
    Choice, Decision, DecisionKind, GameTable, Layout, Opt, Outcome, Seat, SlotId, State, Zone,
};
use vellum_search::ProverStats;

/// How a game ended, read from its final state: the loser's life is at or below the format's
/// limit (`damage`), else the loser has the format's poison count (`poison`), else the loser's
/// library is empty (`decked`), else a win or lose effect ended it (`alternate`, such as the
/// one on Thassa's Oracle).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum End {
    Damage,
    Poison,
    Decked,
    Alternate,
}

impl End {
    /// Every way a game ends, in the order the report lists them.
    pub const ALL: [End; 4] = [End::Damage, End::Poison, End::Decked, End::Alternate];

    /// Its name in records and reports.
    pub fn name(self) -> &'static str {
        match self {
            End::Damage => "damage",
            End::Poison => "poison",
            End::Decked => "decked",
            End::Alternate => "alternate",
        }
    }
}

/// One seat's counts for a game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeatStats {
    /// Turns in which the seat was the active player and was offered a land play at one of
    /// its own priority decisions.
    pub land_turns: u32,
    /// Of those, the turns in which it played no land.
    pub skipped_land_turns: u32,
    /// Resolutions of the seat's spells whose card has an ability that empties its
    /// controller's library ([`vellum_engine::card::Effect::empties_own_library`]).
    pub pile_spells: u32,
    /// What the seat's agent's prover did, for an agent that has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prover: Option<ProverStats>,
}

/// What a played game's tally keeps, by seat of the game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GameStats {
    pub seats: [SeatStats; 2],
    /// How the game ended; none for a draw or a stalled game.
    pub end: Option<End>,
}

/// A spell on the stack that is a pile spell, by the slot of its card, and who controls it.
struct Pending {
    slot: u32,
    controller: Seat,
    pile: bool,
}

/// A seat's current turn of land offers.
#[derive(Clone, Copy, Default)]
struct Turn {
    /// The turn number the seat was last offered a land play in.
    offered: Option<u16>,
    played: bool,
}

/// Reads a game's stats as it is played ([`Tally::events`], [`Tally::decision`]) and at its end
/// ([`Tally::finish`]).
#[derive(Default)]
pub struct Tally {
    stats: GameStats,
    stack: Vec<Pending>,
    turns: [Turn; 2],
}

/// Whether some ability of some face of `def` empties its controller's library.
fn is_pile_spell(def: &CardDef) -> bool {
    def.faces
        .iter()
        .flat_map(|f| f.abilities)
        .any(|a| matches!(a.body(), Behavior::Data(effect) if effect.empties_own_library()))
}

impl Tally {
    /// Reads the events that happened before a decision, in order: a spell's arrival on the
    /// stack and its resolution, which puts its card into a graveyard or onto the battlefield
    /// ([`Reason::Resolve`]).
    pub fn events<L: Layout>(&mut self, t: &GameTable, events: &[Event<L>]) {
        for event in events {
            match event {
                Event::StackArrival { entry } => {
                    if let StackItem::Spell {
                        object,
                        controller,
                        card,
                        ..
                    } = entry.item
                    {
                        self.stack.push(Pending {
                            slot: object.slot.index() as u32,
                            controller,
                            pile: is_pile_spell(t.def(card)),
                        });
                    }
                }
                Event::ZoneChange {
                    object,
                    from: Zone::Stack,
                    reason,
                    ..
                } => {
                    let slot = object.slot.index() as u32;
                    if let Some(i) = self.stack.iter().rposition(|p| p.slot == slot) {
                        let spell = self.stack.remove(i);
                        if spell.pile && *reason == Reason::Resolve {
                            self.stats.seats[spell.controller.index()].pile_spells += 1;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Reads decision `d`, answered by `c` in `s`: a land play offered to the active player at
    /// their own priority, and whether the answer plays one.
    pub fn decision<L: Layout>(&mut self, s: &State<L>, d: &Decision<L>, c: Choice) {
        if d.kind != DecisionKind::Priority
            || d.decider != d.player
            || s.turn().active() != d.player
            || !d
                .candidates
                .options()
                .any(|o| matches!(o, Opt::PlayLand(_) | Opt::PlayLandFace { .. }))
        {
            return;
        }
        let seat = d.player.index();
        let number = s.turn().number();
        if self.turns[seat].offered != Some(number) {
            self.end_turn(seat);
            self.turns[seat] = Turn {
                offered: Some(number),
                played: false,
            };
        }
        if matches!(
            d.candidates.option(c),
            Some(Opt::PlayLand(_) | Opt::PlayLandFace { .. })
        ) {
            self.turns[seat].played = true;
        }
    }

    /// Counts the land turn the seat was in, once it is over.
    fn end_turn(&mut self, seat: usize) {
        let turn = self.turns[seat];
        if turn.offered.is_some() {
            self.stats.seats[seat].land_turns += 1;
            self.stats.seats[seat].skipped_land_turns += u32::from(!turn.played);
        }
    }

    /// The game's stats once it is over in `s` with `outcome`, with each seat's agent's prover
    /// counts.
    pub fn finish<L: Layout>(
        mut self,
        t: &GameTable,
        s: &State<L>,
        outcome: Outcome,
        provers: [Option<ProverStats>; 2],
    ) -> GameStats {
        for (seat, prover) in provers.into_iter().enumerate() {
            self.end_turn(seat);
            self.stats.seats[seat].prover = prover;
        }
        if let Outcome::Win(winner) = outcome
            && let Some(loser) = s
                .players()
                .in_seat_order()
                .find(|&p| !s.team(winner).contains(p))
        {
            let losses = t.format().losses();
            let p = s.player(loser);
            self.stats.end = Some(if p.life() <= L::Life::from(losses.life) {
                End::Damage
            } else if s.player_counters_of(loser, CounterKind::Poison)
                >= L::Count::from(losses.poison)
            {
                End::Poison
            } else if s.library(loser).is_empty() {
                End::Decked
            } else {
                End::Alternate
            });
        }
        self.stats
    }
}
