//! Starts rule changes created by a resolving spell or ability.
//!
//! Implements: none. Starts resolved rule changes for their stated duration (see CR 611.2a).

use vellum_card::{Governed, Named, Objects, Players, Protection, RuleChange, SpecIx};
use vellum_kernel::store::{SeatBound, SeatBoundKind};

use vellum_kernel::reference::Permanent;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::filter;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Continuous, Duration, Subject};

use super::rule_change::{among, named};
use super::{
    bound, change_rule_about, change_rule_by, chosen, combat_rules, lasting, settled_protection,
    spell_cost, start, that_combat,
};

/// [`Effect::ChangeRule`](vellum_card::Effect::ChangeRule): "[Rule change] [duration]"
/// (see CR 613.11): [`change_rule`], for as long as the card says. The outcome is that it did.
/// "You gain protection from the color of your choice" has its controller choose first.
pub(crate) fn change_rule_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Stop> {
    if matches!(
        rule.what,
        Governed::PlayerProtection(Protection::ChosenColor)
    ) {
        settled_protection::choose_for_players(run)?;
    }
    if let Governed::PlayerProtection(from) = rule.what
        && let Some(&target) = from.settled_player()
        && run.one(target).is_none()
    {
        return Ok(Outcome::NOTHING);
    }
    Ok(started(run, rule, duration)?)
}

/// The objects of each side of a rule about pairs that an effect names as it resolves, "[this
/// creature] blocks [that one] this turn if able", in the order that [`paired_rule`] takes them.
fn pair_of(what: &Governed) -> Option<(Objects, Objects)> {
    if let Governed::BlocksIfAble {
        blockers,
        attackers,
    } = *what
        && !what.blocks_every_attacker()
    {
        Some((blockers, attackers))
    } else if let Governed::AttacksPermanentIfAble(attackers, attacked) = *what {
        Some((attackers, attacked))
    } else if let Governed::BlockedBy { attackers, by } = *what {
        Some((attackers, by.targeted_blocker()?))
    } else {
        None
    }
}

/// "During [a player's] next turn", of a rule that keeps to the creatures it began with.
fn during_controllers_next_turn<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
) -> Duration {
    if matches!(rule.players, Players::Target(_)) {
        // "During that player's next turn, the chosen creatures attack if able": of that
        // player's turn alone, whoever controls a creature by then.
        run.one(rule.players)
            .map_or(Duration::ControllersNextTurn, Duration::during_next_turn)
    } else {
        Duration::ControllersNextTurn
    }
}

/// [`change_rule_instruction`] once what its controller chooses is chosen.
#[allow(clippy::too_many_lines, reason = "one arm per kind of rule")]
fn started<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Full> {
    if let Governed::PlayersCreaturesAttackPermanentIfAble(permanent) = rule.what {
        return attack_permanent(run, rule, permanent, duration);
    }
    if duration == vellum_card::Duration::ThatCombat {
        return that_combat::started(run, rule);
    }
    if duration == vellum_card::Duration::WhileTopOfLibrary {
        return about_top_card(run, rule);
    }
    let duration = if duration.names_who_as_it_begins() {
        let Some(duration) = of_who_it_names(run, duration) else {
            return Ok(Outcome::NOTHING);
        };
        duration
    } else if !matches!(duration, vellum_card::Duration::DuringTheirNextTurn) {
        lasting(duration, run.resolution().entry.controller())
    } else if rule.what.awaits_controllers_turn() {
        during_controllers_next_turn(run, rule)
    } else {
        return during_next_turns(run, rule);
    };
    if let Governed::CantPhaseIn(objects) = rule.what {
        return crate::objects::phasing::cant_phase_in(run, rule, objects, duration);
    }
    // See CR 611.2b at `bound_source`: a duration that never begins changes no rule.
    if duration.bound_to_source() && !bound::bound_source_begins(run, duration) {
        return Ok(Outcome::NOTHING);
    }
    if let Some((first, second)) = pair_of(&rule.what) {
        return paired_rule(run, rule, first, second, duration);
    }
    if let Governed::CastOncePerType(objects) = rule.what {
        let players = players_of(run, rule);
        return crate::casting::start_cast_once_per_type(run, objects, players, duration);
    }
    if let Some(creatures) = among::creatures(&rule.what) {
        let players = players_of(run, rule);
        return among::begin(run, rule, creatures, players, duration);
    }
    if rule.what.is_about_what_the_target_damages() {
        return on_what_the_target_damages(run, rule, duration);
    }
    if matches!(rule.what, Governed::BlocksByRandomPiles) {
        // The players make the piles as blockers would be declared, but it is this spell or ability
        // that has them do it, once.
        crate::interpret::note_guess_or_pile(run)?;
    }
    if rule.what.exiled_casts().is_some() {
        return play_exiled(run, rule, duration);
    }
    let about = run.game().table.rule_id(rule).and_then(|id| {
        // A rule of a set of permanents is kept for the player who made it, and its filter is
        // read as the rule is applied (see CR 611.2c).
        let on_a_permanent = !run.game().table.player_rules().contains(id)
            && rule.what.started_group().is_none()
            && !is_about_attacking_you(rule);
        on_a_permanent.then(|| rule.what.about()).flatten()
    });
    if let Some(objects) = about {
        let mut permanents = run.permanents(objects);
        if duration == Duration::WhileCounter {
            permanents = bound::beginning_for(run, duration, None, permanents);
        }
        let mut about = Bitboard::EMPTY;
        while let Some(permanent) = run.state().next_permanent(&mut permanents) {
            // See CR 611.2b: "If the 'for as long as' duration never starts, the effect does
            // nothing."
            if duration == Duration::WhileTapped
                && !run.state().object(permanent.slot()).is_tapped()
            {
                continue;
            }
            about.insert(permanent.slot());
            if let Governed::BlockedBy { by, .. } = rule.what
                && by.remembers_a_choice()
            {
                chosen::unblockable_by_choice(run, rule, permanent, duration)?;
                continue;
            }
            if matches!(rule.what, Governed::AttacksPlayerIfAble(_))
                && matches!(
                    rule.players,
                    Players::ThatPlayer | Players::You | Players::Chosen | Players::Target(_)
                )
            {
                combat_rules::must_attack_named_player(run, rule, permanent, duration)?;
                continue;
            }
            if let Governed::IgnoreShroud(_) = rule.what {
                for_each_player(run, rule, permanent, duration)?;
                continue;
            }
            if let Governed::AttackPlayersOrPlaneswalkers(_, attacked) = rule.what {
                combat_rules::cant_attack_named_players(run, rule, attacked, permanent, duration)?;
                continue;
            }
            let (game, resolution) = run.resolving();
            change_rule_about(game, resolution, rule, permanent, duration)?;
        }
        return Ok(Outcome::acted_on(run.state(), about));
    }
    on_players(run, rule, duration)
}

/// The duration of a rule change that names a player found once, as the effect begins (see
/// CR 611.2a): that of the player's next turn, and that of their control of the source, the
/// player being whoever controls it then (see CR 611.2b at `bound_source`). `None` if there is
/// no such player or source, so that nothing starts.
fn of_who_it_names<L: Layout>(
    run: &mut Run<'_, '_, L>,
    duration: vellum_card::Duration,
) -> Option<Duration> {
    if let vellum_card::Duration::UntilTheirNextTurn(players) = duration {
        return run.one(*players).map(Duration::until_your_next_turn);
    }
    let source = run.resolution().entry.source()?;
    if !run.state().is_current(source) {
        return None;
    }
    let they = run.state().controller(source.slot);
    let bound = SeatBound::new(SeatBoundKind::YouControlSource, they);
    Some(Duration::Seated(bound))
}

/// Starts `rule` about `permanent` once for each player it is for, with their seat beside it: who
/// they are is settled as the effect begins (see CR 611.2c).
#[cold]
#[inline(never)]
fn for_each_player<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    permanent: Permanent<L>,
    duration: Duration,
) -> Result<(), Full> {
    for player in players_of(run, rule).in_seat_order() {
        let (game, resolution) = run.resolving();
        let id = (game.table.rule_id(rule)).expect("a rule change its ability names");
        let seat = u32::try_from(player.index()).expect("a seat index fits in u32");
        let change = Continuous::RuleBy(Subject::Object(permanent.into()), id, seat);
        super::start(game, resolution, change, duration)?;
    }
    Ok(())
}

/// Starts `rule` on each of the players it is for, as an effect of no permanent.
fn on_players<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    duration: Duration,
) -> Result<Outcome<L>, Full> {
    let players = players_of(run, rule);
    if let Governed::CastNamed(Named::FirstTarget) = rule.what {
        return named::stop_the_targets_names(run, rule, players, duration);
    }
    if let Governed::AttackNearest(_) = rule.what {
        crate::combat::direction::begin(run, rule, players, duration)?;
        return Outcome::of(Bitboard::EMPTY, 1);
    }
    if rule.what.spares_those() {
        let before = run.outcome();
        for player in run.state().players_in_turn_order(players) {
            beside_those(run, rule, player, duration)?;
        }
        return Ok(before);
    }
    if matches!(rule.what, Governed::AttackEachOther) {
        combat_rules::must_attack_each_other(run, rule, players, duration)?;
        return Outcome::of(Bitboard::EMPTY, 1);
    }
    if let Some(target) = rule.what.spared_target() {
        return beside_target(run, rule, target, players, duration);
    }
    let by = if is_about_attacking_you(rule) {
        // Who "you" is, whom the declaration of attackers asks about.
        u32::try_from(run.resolution().entry.controller().index()).ok()
    } else {
        spell_cost::started::amount(run, rule)?
    };
    let before = run.outcome();
    let (game, resolution) = run.resolving();
    change_rule_by(game, resolution, rule, by, players, duration)?;
    // "You can't attack that player this turn. You can't sacrifice those creatures this turn.": it
    // is about no object, so "those" still names what the sentence before acted on.
    if matches!(rule.what, Governed::AttackPlayer(_)) {
        return Ok(before);
    }
    Outcome::of(Bitboard::EMPTY, 1)
}

/// Whether `rule` is "creatures [that player] controls can't attack you", or that they attack you if
/// able, an effect on that player that keeps who "you" is: which creatures those are is read as attackers are declared, so it is about one that
/// arrives later too (see CR 611.2c at [`beside_target`]).
fn is_about_attacking_you(rule: &RuleChange) -> bool {
    matches!(
        rule.what,
        Governed::AttackYou(Objects::All { .. })
            | Governed::AttackYouOrYourPlaneswalkers(Objects::All { .. })
            | Governed::AttackYouOrYourPermanents(Objects::All { .. })
            | Governed::PlayersCreaturesAttackYouIfAble
    )
}

/// The players `rule` is for as its effect begins. Those read for the controller are found without
/// a scene, which only a rule change on a target, its owner or controller, "that player" or
/// "defending player" (see CR 508.5) needs.
#[inline]
fn players_of<L: Layout>(run: &mut Run<'_, '_, L>, rule: &RuleChange) -> PlayerSet {
    if matches!(
        rule.players,
        Players::Target(_)
            | Players::OwnerOf(_)
            | Players::ControllerOf(_)
            | Players::ThatPlayer
            | Players::DefendingPlayer
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::YouAnd(_)
            | Players::DamagedThisWay
    ) {
        run.scene().players(rule.players)
    } else {
        let you = run.resolution().entry.controller();
        (run.state().players()).filter(|player| filter::is_for(&rule.players, player, you))
    }
}

/// "Other creatures that player controls can't block this turn." Which creature is left out and
/// who the player is are settled as the effect begins, and the creatures are read as blockers are
/// declared, those that arrive later among them (see [CR 611.2c]): "A continuous effect generated
/// by the resolution of a spell or ability that doesn't modify the characteristics or change the
/// controller of any objects modifies the rules of the game, so it can affect objects that weren't
/// affected when that continuous effect began."
///
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
#[cold]
#[inline(never)]
fn beside_target<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    target: Objects,
    players: PlayerSet,
    duration: Duration,
) -> Result<Outcome<L>, Full> {
    let id = (run.game().table.rule_id(rule)).expect("a rule change its ability names");
    let mut permanents = run.permanents(target);
    let spared = run.state().next_permanent(&mut permanents);
    let (game, resolution) = run.resolving();
    for player in game.state.players_in_turn_order(players) {
        let change = spared.map_or(Continuous::Rule(Subject::Player(player), id), |spared| {
            Continuous::PlayerRuleWith(player, id, spared.into())
        });
        start(game, resolution, change, duration)?;
    }
    Outcome::of(Bitboard::EMPTY, 1)
}

/// "Until end of turn, for as long as that card remains on top of your library, play with the top
/// card of your library revealed" (see [CR 611.2b]): "If the “for as long as” duration never starts, the
/// effect does nothing." The rule change on the player keeps which card it follows
/// ([`crate::state::State::end_off_top`]): the one the instruction before revealed. An empty library
/// revealed none, so nothing starts. It acts on no object, so "that card" of the sentence after it is
/// still the card revealed.
///
/// [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b
#[cold]
#[inline(never)]
fn about_top_card<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
) -> Result<Outcome<L>, Full> {
    let before = run.outcome();
    let revealed = (run.scene()).objects(Objects::Those).sole();
    let Some(card) = revealed.map(|slot| run.state().object_ref(slot)) else {
        return Ok(before);
    };
    let id = (run.game().table.rule_id(rule)).expect("a rule change its ability names");
    let players = players_of(run, rule);
    let (game, resolution) = run.resolving();
    for player in game.state.players_in_turn_order(players) {
        let change = Continuous::PlayerRuleWith(player, id, card);
        start(game, resolution, change, Duration::WhileTopOfLibrary)?;
    }
    Ok(before)
}

/// "If the creature deals damage to a creature this turn, the creature dealt damage can't be
/// regenerated this turn": the effect keeps the target as the object it is now, and the damage it deals
/// from then on puts the rule on each creature that is dealt it
/// (`combat::damage::records::note_the_dealer`). So it covers creatures that arrive later (see CR 611.2c
/// at [`beside_target`]) and goes on once the target has left.
#[cold]
#[inline(never)]
fn on_what_the_target_damages<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    duration: Duration,
) -> Result<Outcome<L>, Full> {
    let id = (run.game().table.rule_id(rule)).expect("a rule change its ability names");
    let mut targets = run.permanents(Objects::Target(SpecIx::new(0)));
    let Some(dealer) = run.state().next_permanent(&mut targets) else {
        return Ok(Outcome::NOTHING);
    };
    let players = players_of(run, rule);
    let (game, resolution) = run.resolving();
    for player in game.state.players_in_turn_order(players) {
        let change = Continuous::PlayerRuleWith(player, id, dealer.into());
        start(game, resolution, change, duration)?;
    }
    Outcome::of(Bitboard::EMPTY, 1)
}

/// "Until end of turn, you may play cards exiled with [this]": the effect names the object whose
/// ability it is, which may have left, and `casting::exiled` reads the cards it exiled whenever the
/// player may play one (see CR 611.2c at [`beside_target`]). An ability with no source exiled none.
#[cold]
#[inline(never)]
fn play_exiled<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    duration: Duration,
) -> Result<Outcome<L>, Full> {
    let Some(source) = run.resolution().source() else {
        return Ok(Outcome::NOTHING);
    };
    let id = (run.game().table.rule_id(rule)).expect("a rule change its ability names");
    let players = players_of(run, rule);
    let (game, resolution) = run.resolving();
    for player in game.state.players_in_turn_order(players) {
        let change = Continuous::PlayerRuleWith(player, id, source);
        start(game, resolution, change, duration)?;
    }
    Outcome::of(Bitboard::EMPTY, 1)
}

/// "Other creatures can't attack", of all but what the instruction before acted on: an effect for
/// `player`, and one on each of those permanents that keeps the same number, by which the rule finds
/// that it is left out ([`Governed::spares_those`]). A permanent that leaves and returns is a new
/// object, which is not left out (see [CR 400.7]): "An object that moves from one zone to another
/// becomes a new object with no memory of, or relation to, its previous existence." The others are
/// read as attackers are declared, those that arrive later among them (see [CR 611.2c]): "A
/// continuous effect generated by the resolution of a spell or ability that doesn't modify the
/// characteristics or change the controller of any objects modifies the rules of the game, so it can
/// affect objects that weren't affected when that continuous effect began." It acts on nothing, so
/// what follows still reads the outcome of the instruction before it.
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
#[cold]
#[inline(never)]
fn beside_those<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    player: crate::ids::Seat,
    duration: Duration,
) -> Result<(), Full> {
    let id = (run.game().table.rule_id(rule)).expect("a rule change its ability names");
    let mut spared = run.permanents(Objects::Those);
    let number = run.state().unused_rule_number(id);
    let change = Continuous::RuleBy(Subject::Player(player), id, number);
    let (game, resolution) = run.resolving();
    start(game, resolution, change, duration)?;
    while let Some(permanent) = run.state().next_permanent(&mut spared) {
        let change = Continuous::RuleBy(Subject::Object(permanent.into()), id, number);
        let (game, resolution) = run.resolving();
        start(game, resolution, change, duration)?;
    }
    Ok(())
}

/// "During target opponent's next turn, creatures that player controls attack [this] if able"
/// (see [CR 508.1d]). Each player gets a requirement of their own, kept with which permanent it is,
/// so one that leaves and returns is not the one to attack (see [CR 400.7]): "An object that moves from
/// one zone to another becomes a new object with no memory of, or relation to, its previous
/// existence." Which creatures there are is read as attackers are declared (see [CR 611.2c]): "A
/// continuous effect generated by the resolution of a spell or ability that doesn't modify the
/// characteristics or change the controller of any objects modifies the rules of the game, so it
/// can affect objects that weren't affected when that continuous effect began."
///
/// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
#[cold]
#[inline(never)]
fn attack_permanent<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    permanent: Objects,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Full> {
    let id = (run.game().table.rule_id(rule)).expect("a rule change its ability names");
    let players = players_of(run, rule);
    let mut permanents = run.permanents(permanent);
    let Some(permanent) = run.state().next_permanent(&mut permanents) else {
        return Ok(Outcome::NOTHING);
    };
    let waits = matches!(duration, vellum_card::Duration::DuringTheirNextTurn);
    let you = run.resolution().entry.controller();
    let (game, resolution) = run.resolving();
    for player in game.state.players_in_turn_order(players) {
        let duration = if waits {
            Duration::during_next_turn(player)
        } else {
            lasting(duration, you)
        };
        let change = Continuous::PlayerRuleWith(player, id, permanent.into());
        start(game, resolution, change, duration)?;
    }
    Outcome::of(Bitboard::EMPTY, 1)
}

/// "Each opponent can't cast [spells] during that player's next turn" (see [CR 611.2a]): "A
/// continuous effect generated by the resolution of a spell or ability lasts as long as stated by
/// the spell or ability creating it". Each player gets an effect of their own, which waits for the
/// next turn that player takes and changes nothing before it
/// ([`vellum_card::Duration::DuringTheirNextTurn`]). It is no part of its source, which may leave.
///
/// [CR 611.2a]: https://yawgatog.com/resources/magic-rules/#R6112a
#[cold]
#[inline(never)]
fn during_next_turns<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
) -> Result<Outcome<L>, Full> {
    let players = players_of(run, rule);
    if rule.what.spares_those() {
        let before = run.outcome();
        for player in run.state().players_in_turn_order(players) {
            beside_those(run, rule, player, Duration::during_next_turn(player))?;
        }
        return Ok(before);
    }
    let by = if is_about_attacking_you(rule) {
        // Who "you" is, whom the declaration of attackers asks about.
        u32::try_from(run.resolution().entry.controller().index()).ok()
    } else {
        spell_cost::started::amount(run, rule)?
    };
    let (game, resolution) = run.resolving();
    for player in game.state.players_in_turn_order(players) {
        let duration = Duration::during_next_turn(player);
        change_rule_by(
            game,
            resolution,
            rule,
            by,
            PlayerSet::only(player),
            duration,
        )?;
    }
    Outcome::of(Bitboard::EMPTY, 1)
}

/// A blocker must block a particular attacker (see [CR 509.1c]), an attacker cannot be
/// blocked by a particular blocker (see [CR 509.1b]), or a creature must attack a particular
/// permanent (see CR 508.1d). Keep both identities as the effect
/// begins (see [CR 611.2c]): "the set of objects it affects is determined when that continuous
/// effect begins." A creature that leaves and returns is no longer either member of the pair (see
/// [CR 400.7]): "An object that moves from one zone to another becomes a new object with no
/// memory of, or relation to, its previous existence."
///
/// A requirement to block is about the blocker alone, so an attacker that is an illegal target
/// must still be blocked, as Feral Contest's ruling says
/// ([`Scene::objects_or_illegal_targets`](crate::interpret::Scene::objects_or_illegal_targets)).
/// A blocker that is an illegal target need not block it (see CR 608.2b).
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
#[cold]
#[inline(never)]
fn paired_rule<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    subjects: Objects,
    partners: Objects,
    duration: Duration,
) -> Result<Outcome<L>, Full> {
    let id = (run.game().table.rule_id(rule)).expect("a rule change its ability names");
    let partners = if matches!(rule.what, Governed::BlocksIfAble { .. }) {
        let named = run.scene().objects_or_illegal_targets(partners);
        run.state().permanents_in(named)
    } else {
        run.permanents(partners)
    };
    let mut permanents = run.permanents(subjects);
    let mut about = Bitboard::EMPTY;
    while let Some(subject) = run.state().next_permanent(&mut permanents) {
        let mut remaining = partners;
        while let Some(partner) = run.state().next_permanent(&mut remaining) {
            about.insert(subject.slot());
            let (game, resolution) = run.resolving();
            let change = Continuous::RuleWith(subject.into(), id, partner.into());
            start(game, resolution, change, duration)?;
        }
    }
    Ok(Outcome::acted_on(run.state(), about))
}
