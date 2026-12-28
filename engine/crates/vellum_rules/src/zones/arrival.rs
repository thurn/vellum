//! How a permanent arrives on the battlefield as an effect creates it or puts it there:
//! tapped, attacking, and with counters ([`Arrival`]). Tokens
//! ([`Effect::CreateTokens`](vellum_card::Effect::CreateTokens)), token copies
//! ([`Effect::CreateCopies`](vellum_card::Effect::CreateCopies)) and permanents put onto the
//! battlefield ([`PutOnto::arrival`](vellum_card::PutOnto::arrival)) all arrive through here.
//!
//! Implements: CR 506.3b, CR 506.3c, CR 508.4

use vellum_card::effect::MOST_ARRIVAL_COUNTERS;
use vellum_card::{Arrival, Attacking, Defenders};
use vellum_kernel::Number as _;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Part, Prompt, Purpose, Stop, Types};
use crate::combat;
use crate::continuous::layers;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::{Layout, Queue};
use crate::replacement::event::Entry;
use crate::resolution::Resolution;
use crate::state::{AttackTarget, CounterKind};

/// Permanents that arrive as `arrival` says under `controller`'s control: what they enter
/// with ([`Arriving::entry`]) and, when they enter attacking, what their controller may
/// choose for each of them to attack.
pub(crate) struct Arriving<L: Layout> {
    /// How each enters: tapped, with its counters, and attacking the first player it may.
    pub entry: Entry<L>,
    /// What each may attack, when its controller has a choice.
    choices: Option<L::Queue<Opt<L>, OPTIONS>>,
}

impl<L: Layout> Arriving<L> {
    /// Whether the permanents may be one stack of tokens: they need no choice of what each
    /// attacks, and they enter with no counters.
    pub fn may_stack(&self) -> bool {
        self.choices.is_none() && self.entry.counters.is_none()
    }
}

/// The counters each permanent of an arrival enters with, their numbers read ([`counters`]).
pub(crate) type ArrivalCounters<L> =
    [Option<(CounterKind, <L as Layout>::Count)>; MOST_ARRIVAL_COUNTERS];

/// Reads how many of each kind of counter a permanent arriving as `arrival` says enters with,
/// before anything moves. A number of 0 gives none.
pub(crate) fn counters<L: Layout>(
    run: &mut Run<'_, '_, L>,
    arrival: Arrival,
) -> Result<ArrivalCounters<L>, Full> {
    let mut read = [None; MOST_ARRIVAL_COUNTERS];
    debug_assert!(arrival.counters.len() <= read.len(), "the definition check");
    for (place, &(kind, count)) in read.iter_mut().zip(arrival.counters) {
        let n = run.scene().amount(count)?;
        *place = (!n.is_zero()).then_some((kind, n));
    }
    Ok(read)
}

/// The players one of whom a permanent arriving attacking as `how` says attacks. "Tapped and
/// attacking" names nobody, so it is any defending player ([CR 508.4]): "its controller chooses
/// which defending player, planeswalker a defending player controls, or battle a defending player
/// protects it's attacking as it enters the battlefield". Those are not the opponents of whoever
/// controls the ability: an opponent's creature may be what attacks, and its controller be told to
/// create the token.
///
/// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
pub(crate) fn defending<L: Layout>(run: &mut Run<'_, '_, L>, how: Attacking) -> PlayerSet {
    match how {
        Attacking::Players(Defenders::EachOpponent) => run.state().defending_players(),
        Attacking::Players(_) | Attacking::ThatPlayer => {
            (how.defenders()).map_or(PlayerSet::NOBODY, |players| run.scene().players(*players))
        }
        Attacking::WhatCostAttacked => PlayerSet::NOBODY,
    }
}

/// How permanents arrive under `controller`'s control as `arrival` says, attacking one of
/// `defending` when it says "attacking".
///
/// It enters tapped as it says, so it never "becomes tapped" (see [CR 603.2e]): "An ability
/// that triggers when a permanent “becomes tapped” or “becomes untapped” doesn't trigger if
/// the permanent enters the battlefield in that state." Its counters are on it as it arrives
/// (see [CR 122.6]): "This refers to putting counters on that object while it’s on the
/// battlefield and also to an object that’s given counters as it enters the battlefield."
///
/// It attacks one of `defending`, or a planeswalker or battle of theirs, as its controller
/// chooses ([CR 508.4]): "If a creature is put onto the battlefield attacking, its controller
/// chooses which defending player, planeswalker a defending player controls, or battle a
/// defending player protects it's attacking as it enters the battlefield". Only the attacking
/// player's permanents can be ([CR 506.3b]): "If an effect would put a creature onto the
/// battlefield attacking under the control of any player except an attacking player, that
/// creature does enter the battlefield, but it's never considered to be an attacking
/// creature." There is an attacking player only during combat (see [CR 506.2]): "During the
/// combat phase, the active player is the attacking player". Nor can it attack a player who is
/// not a defending player ([CR 506.3c]): the creature "does enter the battlefield, but it's
/// never considered to be an attacking creature."
///
/// [CR 603.2e]: https://yawgatog.com/resources/magic-rules/#R6032e
/// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
/// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
/// [CR 506.3b]: https://yawgatog.com/resources/magic-rules/#R5063b
/// [CR 506.2]: https://yawgatog.com/resources/magic-rules/#R5062
/// [CR 506.3c]: https://yawgatog.com/resources/magic-rules/#R5063c
pub(crate) fn plan<L: Layout>(
    game: &Game<'_, L>,
    arrival: Arrival,
    counters: ArrivalCounters<L>,
    controller: Seat,
    defending: PlayerSet,
) -> Result<Arriving<L>, Full> {
    let mut entry = entry(arrival, counters);
    // "That opponent" and no planeswalker of theirs: nothing is chosen.
    let that_player = arrival.attacking == Some(Attacking::ThatPlayer);
    let Some(whom) = (match arrival.attacking {
        Some(Attacking::Players(whom)) => Some(whom),
        Some(Attacking::ThatPlayer) => Some(Defenders::ThatPlayer),
        Some(Attacking::WhatCostAttacked) | None => None,
    }) else {
        return Ok(Arriving {
            entry,
            choices: None,
        });
    };
    let s = &*game.state;
    let attacked = (combat::in_combat(s.turn().step()) && s.turn().active() == controller)
        .then(|| {
            let attackable = defending.filter(|player| s.defending_players().contains(player));
            s.players_in_turn_order(attackable).next()
        })
        .flatten();
    entry.attacking = attacked.map(AttackTarget::Player);
    let choices = attacked
        .filter(|_| !that_player)
        .map(|_| {
            let mut opts = combat::attack_targets(s)?;
            // Only `defending` may be attacked (see CR 506.2: "that player, planeswalkers they
            // control, and battles they protect may be attacked"), so a planeswalker another
            // defending player controls is not offered either.
            opts.retain(|opt| {
                if let Opt::AttackPlayer(p) = opt {
                    return defending.contains(*p);
                }
                if let Opt::Defender(Some(slot)) = opt {
                    // "That player or a planeswalker they control" specifies what may be
                    // attacked (CR 508.4). Only an unrestricted arrival can attack a battle.
                    if s.derived(*slot).types.contains(Types::BATTLE) {
                        return whom == Defenders::EachOpponent
                            && s.protector(*slot).is_some_and(|p| defending.contains(p));
                    }
                    return defending.contains(s.controller(*slot));
                }
                true
            });
            Ok::<_, Full>(opts)
        })
        .transpose()?
        .filter(|opts| opts.len() > 1);
    Ok(Arriving { entry, choices })
}

/// How a permanent arriving as `arrival` says enters, but for what it attacks: tapped, and
/// with its counters (see CR 122.6).
pub(crate) fn entry<L: Layout>(arrival: Arrival, counters: ArrivalCounters<L>) -> Entry<L> {
    let mut entry = Entry {
        tapped: arrival.tapped,
        ..Entry::default()
    };
    for &(kind, n) in counters.iter().flatten() {
        (entry.enters_with(kind, n))
            .expect("the definition check bounds how many kinds a card gives");
    }
    entry
}

/// Has `controller` choose what each of `arrived`, which arrived as `arriving` says, attacks,
/// when there is a choice, and takes out of combat each that is not a creature (see
/// CR 506.3a).
pub(crate) fn aim<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    controller: Seat,
    arrived: Bitboard<L::Slot>,
    arriving: &Arriving<L>,
) -> Result<(), Stop> {
    if arriving.entry.attacking.is_none() {
        return Ok(());
    }
    super::attacking::leave_noncreatures(game, arrived)?;
    if let Some(opts) = &arriving.choices {
        // Show the permanents while their controller chooses. As with other choices during
        // resolution, the engine replays the instruction with each answer as it arrives.
        let prompt = Prompt::new(Purpose::Attack).part(Part::Aim);
        let attackers = arrived.filter(|slot| game.state.object(slot).is_attacking());
        for &slot in game.state.in_game_order(game.table, attackers)?.iter() {
            let aimed = Bitboard::single(slot);
            let chosen =
                choices::aim(game, resolution, controller, aimed, opts.as_slice(), prompt)?;
            let target = if let Opt::AttackPlayer(player) = chosen {
                AttackTarget::Player(player)
            } else {
                let Opt::Defender(walker) = chosen else {
                    unreachable!("a defender")
                };
                // The player it arrived attacking.
                let Some(walker) = walker else {
                    continue;
                };
                combat::battles::attacked(game.state, walker)
            };
            if let Some(permanent) = game.state.permanent_at(slot) {
                game.state.choose_attacked(permanent, target);
                // What it attacks can be read by a static ability, and the next permanent's
                // choice reads whether what it attacks is a battle.
                layers::refresh(game.state, game.table, game.sink)?;
            }
        }
    }
    Ok(())
}

/// Creates tokens with `make` that an effect would have `player` create, arriving as `arrival` says
/// ([`plan`], then [`aim`]). `make` takes the player who creates them, which another effect may
/// change ([`crate::replacement::creator`]), how each enters and whether they may be one stack of
/// tokens, and returns them. What they attack is asked of the player who creates them, so tokens
/// that one who is not the attacking player creates are "never considered to be" attacking (see
/// CR 506.3b). An arrival of [`Arrival::NONE`] costs one compare.
pub(crate) fn arrive<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    (arrival, counters): (Arrival, ArrivalCounters<L>),
    defending: PlayerSet,
    make: impl FnOnce(&mut Game<'_, L>, Seat, Entry<L>, bool) -> Result<Bitboard<L::Slot>, Full>,
) -> Result<Bitboard<L::Slot>, Stop> {
    let controller = crate::replacement::creator(game, player)?;
    if arrival.is_none() {
        return Ok(make(game, controller, Entry::default(), true)?);
    }
    let arrival = (arrival, counters);
    arrive_cold(game, resolution, controller, arrival, defending, make)
}

#[cold]
#[inline(never)]
fn arrive_cold<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    controller: Seat,
    (arrival, counters): (Arrival, ArrivalCounters<L>),
    defending: PlayerSet,
    make: impl FnOnce(&mut Game<'_, L>, Seat, Entry<L>, bool) -> Result<Bitboard<L::Slot>, Full>,
) -> Result<Bitboard<L::Slot>, Stop> {
    let arriving = plan(game, arrival, counters, controller, defending)?;
    let arrived = make(game, controller, arriving.entry, arriving.may_stack())?;
    aim(game, resolution, controller, arrived, &arriving)?;
    Ok(arrived)
}
