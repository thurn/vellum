//! Goad ([CR 701.15](https://yawgatog.com/resources/magic-rules/#R70115)): an effect that goads
//! creatures, and the combat requirements a goaded creature has, which the declaration of
//! attackers obeys (`combat::requirements`).
//!
//! A goad is an Effects entry on the creature that starts [`vellum_card::GOADED`] until the next
//! turn of the goading player, so the entry's duration names the player
//! ([`State::goaders`]). A creature may also be goaded for as long as something else says
//! ([`vellum_card::Governed::GoadedMatching`]), and [`State::goaders_of`] reads both. Every function the declaration calls is out of line and asked only
//! in a game with a card that goads ([`RuleKind::Goaded`]).
//!
//! Implements: CR 701.15

use vellum_card::{Filter, GOADED, Objects, Types};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::combat::{attackable, attacks_others, attacks_permanent, attacks_player, player_room};
use crate::continuous::combat_rules::{attacks_for_free, combat_rules_on};
use crate::continuous::start;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::resolution::Resolution;
use crate::state::{AttackTarget, Continuous, Duration, RuleKind, State, Subject, Zone};
use crate::table::GameTable;
use vellum_kernel::reference::{Permanent, Permanents};

/// `player` goads the creature `permanent` ([CR 701.15a]): "Certain spells and abilities can
/// goad a creature. Until the next turn of the controller of that spell or ability, that
/// creature is goaded." Nothing happens if `player` goaded it already ([CR 701.15d]): "Once a
/// player has goaded a creature, the same player goading it again has no effect. Doing so
/// doesn't create additional combat requirements." A static ability
/// of theirs that goads it is no reason to refuse, since this goad may outlast it, and
/// [`State::goaders_of`] counts the player once. Whether it did.
///
/// [CR 701.15a]: https://yawgatog.com/resources/magic-rules/#R70115a
/// [CR 701.15d]: https://yawgatog.com/resources/magic-rules/#R70115d
pub fn goad<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    permanent: Permanent<L>,
    player: Seat,
) -> Result<bool, Full> {
    let Some(permanent) = game.state.permanent(permanent.into()) else {
        return Ok(false);
    };
    let goaded = (game.table.rule_id(&GOADED))
        .expect("the card table numbers the rule change of every ability that goads");
    let object = permanent.into();
    if game.state.goaders(object, goaded).contains(player) {
        return Ok(false);
    }
    let change = Continuous::Rule(Subject::Object(object), goaded);
    start(
        game,
        resolution,
        change,
        Duration::until_your_next_turn(player),
    )?;
    Ok(true)
}

/// [`Effect::Goad`](vellum_card::Effect::Goad): "Goad [objects]", by the controller of what is
/// resolving, in the order the permanents are on the battlefield. The outcome is the
/// creatures it goaded.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let permanents = run.permanents(objects);
    each(run, permanents)
}

/// [`KeywordEffect::GoadNamedHere`](vellum_card::KeywordEffect::GoadNamedHere): "goad all creatures
/// with a name chosen for this", of the names its source remembers
/// ([`State::names_chosen_by`]) and the one this resolution chose. The creatures are those on the battlefield now, so one
/// that enters later is not goaded.
#[cold]
#[inline(never)]
pub(crate) fn named_here<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Full> {
    let mut values: Vec<_> = (run.scene().subject.of.source)
        .map_or_default(|source| run.state().names_chosen_by(source));
    values.extend(run.chosen_value());
    let creatures = run.permanents(Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Types(Types::CREATURE),
    });
    let table = run.game().table;
    let s = run.state();
    let named = creatures.filter(|slot| {
        (values.iter())
            .filter_map(|value| value.card_name(table))
            .any(|name| !name.is_empty() && s.has_name(table, slot, name))
    });
    each(run, named)
}

/// The controller of what is resolving goads each of the permanents `left`.
fn each<L: Layout>(run: &mut Run<'_, '_, L>, mut left: Permanents<L>) -> Result<Outcome<L>, Full> {
    let player = run.resolution().entry.controller();
    let mut goaded = Bitboard::EMPTY;
    while let Some(permanent) = run.state().next_permanent(&mut left) {
        let (game, resolution) = run.resolving();
        if goad(game, resolution, permanent, player)? {
            goaded.insert(permanent.slot());
        }
    }
    Ok(Outcome::acted_on(run.state(), goaded))
}

/// [`KeywordEffect::Ungoad`](vellum_card::KeywordEffect::Ungoad): each of the permanents `objects`
/// names is no longer goaded by what goaded it until some player's next turn ([CR 701.15a]). An
/// effect with a duration of its own and a static ability go on (see CR 611.2a and see CR 611.3a), so a
/// creature that one of them is about stays goaded. The outcome is the permanents that a goad
/// ended on.
///
/// [CR 701.15a]: https://yawgatog.com/resources/magic-rules/#R70115a
#[cold]
#[inline(never)]
pub(crate) fn end<L: Layout>(run: &mut Run<'_, '_, L>, objects: Objects) -> Outcome<L> {
    let permanents = run.permanents(objects).slots();
    let game = run.game();
    let ended = (game.table.rule_id(&GOADED)).map_or(Bitboard::EMPTY, |goaded| {
        game.state.end_goads(permanents, goaded)
    });
    Outcome::acted_on(run.state(), ended)
}

/// How many of the combat requirements of a creature `goaders` goaded it can obey by
/// attacking. Each goad makes two ([CR 701.15b]): "A goaded creature attacks each combat if
/// able and attacks a player other than the controller of the permanent, spell, or ability
/// that caused it to be goaded if able." And each goader's count ([CR 701.15c]): "A creature
/// can be goaded by multiple players. Doing so creates additional combat requirements." So one requirement to attack for each goader, and
/// one to attack a player other than each, of which the defending player it attacks obeys
/// those of the other goaders. `toward` counts the creature's other requirements that only
/// attacking a given player obeys (encore's "attacks that opponent this turn if able"), which
/// add to those. A player that costs mana to attack obeys none of either kind (see CR 508.1d:
/// "If a creature can't attack unless a player pays a cost, that player is not required to pay
/// that cost"). Nor does one the creature can't attack, since requirements are obeyed "without
/// disobeying any restrictions" (see CR 508.1d).
///
/// [CR 701.15b]: https://yawgatog.com/resources/magic-rules/#R70115b
/// [CR 701.15c]: https://yawgatog.com/resources/magic-rules/#R70115c
#[cold]
#[inline(never)]
pub(crate) fn obeyed_by_attacking<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    goaders: PlayerSet,
    toward: impl Fn(Seat) -> u32,
) -> Result<u32, Full> {
    let barred = attackable::barred(s, t, attacker).unattackable();
    let mut best = 0;
    for player in s.defending_players().in_seat_order() {
        if barred.contains(player) || player_room(s, t, player) == Some(0) {
            continue;
        }
        best = best.max(of_a_player(s, t, attacker, goaders, player, &toward)?);
    }
    Ok(goaders.count() + best)
}

/// The requirements to attack a player other than one of `goaders`, and those `toward` counts,
/// that `attacker` obeys by attacking `player`: none if attacking them costs it mana.
pub(crate) fn of_a_player<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    goaders: PlayerSet,
    player: Seat,
    toward: &impl Fn(Seat) -> u32,
) -> Result<u32, Full> {
    if !attacks_for_free(s, t, attacker, AttackTarget::Player(player))? {
        return Ok(0);
    }
    Ok(goaders.without(player).count() + toward(player))
}

/// Keeps of the targets offered to `attacker` those that obey the most of its requirements to
/// attack a player: to attack a player other than a goader ([CR 701.15b]), and to attack some
/// players this turn or each combat (`combat::attacks_player`) or a player other than an effect's own
/// (`combat::attacks_others`). A planeswalker or a battle obeys none of them,
/// since attacking it is attacking no player, but it may obey one to attack that permanent
/// (`combat::attacks_permanent`). Nothing changes for a creature with neither.
///
/// `Opt::Defender(None)` is the defending player of a game of two, the one each player has.
/// A game with more defending players offers each as an `Opt::AttackPlayer`, and keeps those
/// that obey the most ([`keep_players`]): requirements to attack a specific player apply only
/// to creatures attacking that player (see CR 802.3a).
///
/// [CR 701.15b]: https://yawgatog.com/resources/magic-rules/#R70115b
#[cold]
#[inline(never)]
pub(crate) fn keep_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    targets: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let goaders = s.goaders_of(t, attacker);
    let rules = attacks_player::aimed_rules(t, combat_rules_on(s, t, attacker));
    let toward = |player| {
        attacks_player::obeyed_by(s, t, attacker, rules, player)
            + attacks_player::of_hosts(s, t, attacker, Some(player))
            + attacks_player::of_effects_on_controller(s, t, attacker, player)
            + attacks_others::obeyed_by(s, t, attacker, player)
    };
    if !t.rules_of(RuleKind::AttacksPermanent).is_empty() {
        return attacks_permanent::keep_targets(s, t, attacker, goaders, &toward, targets);
    }
    if goaders.is_empty()
        && rules.is_empty()
        && attacks_others::count(s, t, attacker) == 0
        && attacks_player::of_hosts(s, t, attacker, None) == 0
    {
        return Ok(());
    }
    if s.defending_players().count() > 1 {
        return keep_players(s, t, attacker, goaders, &toward, targets);
    }
    if !targets.as_slice().contains(&Opt::Defender(None)) {
        return Ok(());
    }
    let Some(defending) = s.defending_players().sole() else {
        return Ok(());
    };
    if of_a_player(s, t, attacker, goaders, defending, &toward)? == 0 {
        return Ok(());
    }
    let mut kept: L::Queue<Opt<L>, OPTIONS> = Default::default();
    kept.push(Opt::Defender(None))?;
    *targets = kept;
    Ok(())
}

/// [`keep_targets`] in a game with more than one defending player: of the players offered,
/// keeps those attacking whom obeys the most requirements, if attacking any obeys one.
fn keep_players<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    goaders: PlayerSet,
    toward: &impl Fn(Seat) -> u32,
    targets: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let mut best = 0;
    let mut kept: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for &opt in targets.as_slice() {
        let Opt::AttackPlayer(player) = opt else {
            continue;
        };
        let obeyed = of_a_player(s, t, attacker, goaders, player, toward)?;
        if obeyed > best {
            best = obeyed;
            kept = Default::default();
        }
        if obeyed == best {
            kept.push(opt)?;
        }
    }
    if best > 0 {
        *targets = kept;
    }
    Ok(())
}
