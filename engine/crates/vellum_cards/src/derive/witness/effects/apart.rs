//! Openings for effects whose recipient or amount the earlier openings leave in doubt: another
//! object or a neighbouring number would have ended those the same way.
//!
//! Each starts from a board with only lands, the source and what the effect needs, so few
//! questions are asked and every answer to them is played. Several reach the activated
//! abilities of a card whose other ability triggers at the beginning of a turn, such as echo:
//! the generator plays such a card from the turn before and without witnesses
//! (`position::early`), so nothing else puts a large creature or a sweep beside it.

use std::cell::{Cell, RefCell};

use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, Condition, CounterKind, Effect, FaceIx, Filter,
    KeywordEffect, LibraryRest, Node, Objects, Players, Recipients, Subject, Taken, Tally,
    TargetKind, TriggerEvent, TurnStep, Types,
};
use vellum_engine::Zone;
use vellum_scenario::{Action, P0, P1, Permanent};

use super::has_effect;
use super::sequences::{add_mana_lands, find_safe_permanent, strip_nonland_permanents};
use super::sequences_board::ensure_tapped;
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN, always_shuffles, early, partners};
use crate::derive::recipe::{Opening, cast_partner, matches, players};
use crate::derive::witness::damage::{add_permanent, pick_surviving_recipient};
use crate::derive::witness::library::DIG_FILLER_POOL;
use crate::{CARDS, names, props};

/// The openings of this module, played after every other opening of `def` so that no earlier
/// scenario's number changes.
pub(in crate::derive) fn apart_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for (i, ability) in def.front().abilities.iter().enumerate() {
        out.extend(dig_to_the_last_card(def, i, ability));
        out.extend(regenerate_early_card(def, i, ability));
        surviving_recipients(def, i, ability, &mut out);
        out.extend(untap_the_source(def, ability));
        out.extend(untap_another(def, i, ability));
        out.extend(help_another_attacker(def, ability));
        out.extend(hit_with_two(def, ability));
        out.extend(cast_what_a_trigger_exiled(def, i, ability));
        out.extend(connive_with_another(def, i, ability));
        out.extend(sacrifice_from_several(def, i, ability));
        out.extend(choose_after_a_draw(def, i, ability));
    }
    out.extend(untap_by_granted_ability(def));
    out
}

pub(super) const IN_PLAY: Place = Place::Battlefield(FaceIx::FRONT);

/// The place `def` starts in for its ability to be used by [`play`].
pub(super) fn place_of(ability: &Ability) -> Place {
    let enters = ability
        .trigger()
        .is_some_and(|t| t.event == TriggerEvent::Enters && matches!(t.subject, Subject::This));
    if ability.kind() == AbilityKind::Spell || enters {
        Place::Hand
    } else {
        IN_PLAY
    }
}

/// An opening with no permanents but lands and, where it starts in play, the source. A card
/// that triggers before the main phase keeps the start from the turn before: the oracles play
/// the whole turn a scenario starts in, so its trigger would happen there anyway.
pub(super) fn bare(def: &'static CardDef, place: Place, label: impl Into<String>) -> Opening {
    let mut opening = Opening::new(def, place, label);
    let keep = (place != Place::Hand).then_some(def.name);
    strip_nonland_permanents(&mut opening, P0, keep);
    strip_nonland_permanents(&mut opening, P1, None);
    opening
}

/// Add what makes ability `i` of `def` resolve on player 0's turn. False when this module has
/// no way to use such an ability.
pub(super) fn play(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
    opening: &mut Opening,
) -> bool {
    let Ok(index) = u8::try_from(i) else {
        return false;
    };
    if place_of(ability) == Place::Hand {
        add_mana_lands(opening, P0, def.front().cost);
        opening.cast(def, P0, def.name);
        return true;
    }
    if ability.kind() == AbilityKind::Activated && ability.zones().contains(Zone::Battlefield) {
        add_mana_lands(opening, P0, ability.cost().mana);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate(P0, def.name, index)));
        return true;
    }
    let Some(trigger) = ability.trigger().filter(|t| !t.delayed) else {
        return false;
    };
    match (trigger.event, trigger.subject) {
        (TriggerEvent::Dies | TriggerEvent::Leaves, Subject::This) => {
            opening.permanent(P0, names::PLAINS);
            opening.permanent(P0, names::PLAINS);
            opening.cast(def, P0, names::GET_LOST);
            opening.aim(P0, def.name);
        }
        (TriggerEvent::Step(step), _) if players(trigger.whose).contains(&P0) => {
            // An upkeep trigger needs a turn to begin. Starting in the end step before it asks
            // for no attack on the way.
            if step < TurnStep::PrecombatMain {
                opening.start = opening.start.at(TURN - 1, P1, TurnStep::End);
                opening.stimuli.clear();
            }
            opening.stimuli.push(Stimulus::PassUntil(TURN, step));
        }
        (TriggerEvent::Attacks | TriggerEvent::DealsDamage { .. }, Subject::This) => {
            opening.stimuli.push(Stimulus::AttackThrough(TURN));
        }
        (TriggerEvent::Attacks, Subject::AttachedTo) => {
            let Some(equip) = super::equip_ability(def.front()) else {
                return false;
            };
            add_mana_lands(
                opening,
                P0,
                def.front().abilities[usize::from(equip)].cost().mana,
            );
            opening.permanent(P0, props::GREEN_CREATURE.card);
            opening.stimuli.extend([
                Stimulus::Try(Action::activate(P0, def.name, equip)),
                Stimulus::PassUntil(TURN, TurnStep::DeclareBlockers),
            ]);
        }
        _ => return false,
    }
    true
}

/// The first value `wanted` finds among an ability's instructions.
pub(super) fn find<T: Copy>(ability: &Ability, wanted: impl Fn(&Effect) -> Option<T>) -> Option<T> {
    let found = Cell::new(None);
    has_effect(ability, &|e| {
        found.set(wanted(e));
        found.get().is_some()
    });
    found.get()
}

/// A creature spell that costs nothing. A scenario's end compares only the size of a hand, so
/// which card an effect left there shows only when someone plays it.
pub(super) const FREE_SPELL: &str = props::COLORLESS_CREATURE.card;

/// Look at the top N cards where only card N can be taken, and draw and cast the card below it
/// next turn. Looking at one fewer finds nothing to take. Looking at one more puts the next
/// card on the bottom with the rest, so it is not drawn. Both libraries are the same, so a
/// look by the other player shows too.
fn dig_to_the_last_card(def: &'static CardDef, i: usize, ability: &Ability) -> Option<Opening> {
    let (look, filter, bottom) = find(ability, |e| match *e {
        Effect::Dig {
            look: Amount::Fixed(look @ 2..=10),
            take,
            rest,
            ..
        } => {
            let filter = match take {
                Taken::Choose(choose)
                | Taken::ChooseLooked(choose)
                | Taken::ChooseThen(_, choose)
                | Taken::ChooseThenRevealed(_, choose) => choose.filter,
                Taken::MayTakeRevealed(filter) => filter,
                _ => Filter::Any,
            };
            Some((
                usize::from(look),
                filter,
                matches!(rest, LibraryRest::Bottom(_)),
            ))
        }
        _ => None,
    })?;
    // Each oracle shuffles in its own way, so its next draw would differ.
    if has_effect(ability, &always_shuffles) {
        return None;
    }
    let fits = |card: &str| {
        CARDS
            .get(card)
            .is_some_and(|c| matches(filter, c, P0, Zone::Library))
    };
    let pool: Vec<_> = DIG_FILLER_POOL
        .into_iter()
        .filter(|&card| card != def.name && (filter == Filter::Any || !fits(card)))
        .collect();
    if pool.is_empty() || def.name == FREE_SPELL {
        return None;
    }
    let mut library: Vec<_> = pool.iter().copied().cycle().take(look + 4).collect();
    library[look] = FREE_SPELL;
    if filter != Filter::Any {
        library[look - 1] = partners::library_matches(def, filter, 2)
            .into_iter()
            .find(|&card| card != FREE_SPELL)?;
    }
    let mut opening = bare(
        def,
        place_of(ability),
        format!("take the last of {look} cards looked at"),
    );
    if !play(def, i, ability, &mut opening) {
        return None;
    }
    for &card in &library {
        opening.admit(def, card);
    }
    let library = Vec::leak(library);
    for player in &mut opening.start.setup.players {
        player.library = library;
    }
    if bottom {
        opening.stimuli.extend([
            Stimulus::PassUntil(TURN + 2, TurnStep::PrecombatMain),
            Stimulus::Try(Action::cast(P0, FREE_SPELL)),
        ]);
    }
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Regenerate a creature with a card that starts early, then destroy every creature, which
/// uses the shield.
fn regenerate_early_card(def: &'static CardDef, i: usize, ability: &Ability) -> Option<Opening> {
    if ability.kind() != AbilityKind::Activated || !early(def, IN_PLAY) {
        return None;
    }
    let objects = find(ability, |e| match *e {
        Effect::Regenerate(objects) => Some(objects),
        _ => None,
    })?;
    let mut opening = bare(def, IN_PLAY, "regenerate then sweep");
    for _ in 0..4 {
        opening.permanent(P0, names::PLAINS);
    }
    if !play(def, i, ability, &mut opening) {
        return None;
    }
    if let (Objects::Target(_), [target]) = (objects, ability.targets()) {
        let creature = find_safe_permanent(def, |c| {
            c.front().types.contains(Types::CREATURE)
                && matches(target.filter, c, P0, Zone::Battlefield)
        })?;
        opening.permanent(P0, creature);
        opening.admit(def, creature);
        opening.aim(P0, creature);
    }
    opening.cast(def, P0, names::DAY_OF_JUDGMENT);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Deal a fixed amount of damage to a creature that survives one more than that, so the damage
/// marked on it is the amount dealt. These are the abilities of a card that starts early, which
/// the witness with a large creature leaves out, those that trigger at a step, and those that
/// damage each *other* permanent of a group.
fn surviving_recipients(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
    out: &mut Vec<Opening>,
) {
    let found = RefCell::new(Vec::new());
    has_effect(ability, &|e| {
        let Effect::DealDamage {
            to: Recipients::Permanents(objects) | Recipients::Both(_, objects),
            amount: Amount::Fixed(amount @ 1..),
        } = *e
        else {
            return false;
        };
        let (filter, grouped) = match objects {
            Objects::Target(target) => match ability.targets().get(target.index()) {
                Some(spec)
                    if matches!(
                        spec.kind,
                        TargetKind::Permanent | TargetKind::PermanentOrPlayer
                    ) =>
                {
                    (spec.filter, false)
                }
                _ => return false,
            },
            Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter,
            }) => (filter, true),
            _ => return false,
        };
        found.borrow_mut().push((filter, amount, grouped));
        false
    });
    let unreached = ability
        .trigger()
        .is_some_and(|t| matches!(t.event, TriggerEvent::Step(_)))
        || ability.kind() == AbilityKind::Activated && early(def, IN_PLAY);
    for (filter, amount, grouped) in found.into_inner() {
        if !grouped && !unreached {
            continue;
        }
        let Some((seat, recipient)) = pick_surviving_recipient(def, filter, amount, &|_| false)
        else {
            continue;
        };
        let mut opening = bare(
            def,
            place_of(ability),
            format!("deal {amount} to a creature that survives"),
        );
        add_permanent(&mut opening, def, seat, recipient);
        if !play(def, i, ability, &mut opening) {
            continue;
        }
        if !grouped {
            opening.aim(P0, recipient.card);
        }
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Start with the source tapped and cast what its "untap this creature" trigger waits for. A
/// scenario's end does not compare which mana sources are tapped, so one of those attacks.
fn untap_the_source(def: &'static CardDef, ability: &Ability) -> Option<Opening> {
    let trigger = ability.trigger()?;
    let (Subject::A(filter) | Subject::Another(filter)) = trigger.subject else {
        return None;
    };
    let zone = match trigger.event {
        TriggerEvent::Enters => Zone::Battlefield,
        TriggerEvent::Casts => Zone::Stack,
        _ => return None,
    };
    if !players(trigger.whose).contains(&P0)
        || !has_effect(ability, &|e| matches!(e, Effect::Untap(Objects::This)))
    {
        return None;
    }
    let partner = cast_partner(def, P0, filter, zone)?;
    let mut opening = bare(def, IN_PLAY, "untap the tapped source");
    ensure_tapped(&mut opening, P0, def.name);
    add_mana_lands(&mut opening, P0, CARDS.get(partner)?.front().cost);
    opening.cast(def, P0, partner);
    if def
        .front()
        .abilities
        .iter()
        .any(|a| a.kind() == AbilityKind::Mana)
    {
        opening.stimuli.push(Stimulus::AttackThrough(TURN));
    }
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Untap the tapped source with an untap ability it grants itself.
fn untap_by_granted_ability(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for (i, ability) in def.front().grants.iter().enumerate() {
        if ability.kind() != AbilityKind::Activated
            || !has_effect(ability, &|e| matches!(e, Effect::Untap(Objects::This)))
        {
            continue;
        }
        let Ok(index) = u8::try_from(i) else {
            continue;
        };
        let mut opening = bare(def, IN_PLAY, format!("untap by granted ability {i}"));
        ensure_tapped(&mut opening, P0, def.name);
        add_mana_lands(&mut opening, P0, ability.cost().mana);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate_granted(P0, def.name, index)));
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
    out
}

/// Target a tapped permanent other than the untapped source with a trigger that untaps it.
fn untap_another(def: &'static CardDef, i: usize, ability: &Ability) -> Option<Opening> {
    ability.trigger()?;
    let [target] = ability.targets() else {
        return None;
    };
    if place_of(ability) == Place::Hand
        || target.kind != TargetKind::Permanent
        || !has_effect(ability, &|e| matches!(e, Effect::Untap(Objects::Target(_))))
    {
        return None;
    }
    let partner = [props::ARTIFACT.card, props::GREEN_CREATURE.card]
        .into_iter()
        .find(|&name| {
            name != def.name
                && CARDS
                    .get(name)
                    .is_some_and(|c| matches(target.filter, c, P0, Zone::Battlefield))
        })
        .or_else(|| {
            find_safe_permanent(def, |c| matches(target.filter, c, P0, Zone::Battlefield))
        })?;
    let mut opening = bare(def, place_of(ability), "untap another permanent");
    ensure_tapped(&mut opening, P0, partner);
    opening.admit(def, partner);
    if !play(def, i, ability, &mut opening) {
        return None;
    }
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Attack beside a second creature that the source's attack trigger can target. Each attack
/// and each target is played, and the changed power shows before damage.
fn help_another_attacker(def: &'static CardDef, ability: &Ability) -> Option<Opening> {
    let trigger = ability.trigger()?;
    let [target] = ability.targets() else {
        return None;
    };
    if !matches!(
        trigger.event,
        TriggerEvent::Attacks | TriggerEvent::PlayerAttacks(_) | TriggerEvent::AttacksWith(_)
    ) || !players(trigger.whose).contains(&P0)
        || !has_effect(ability, &|e| {
            matches!(
                e,
                Effect::Modify {
                    objects: Objects::Target(_),
                    ..
                }
            )
        })
    {
        return None;
    }
    let (mut attacking, mut subtype) = (false, None);
    target.filter.walk(&mut |node| match node {
        Node::Filter(Filter::Attacking) => attacking = true,
        Node::Filter(f @ Filter::SubtypeWord(_)) => subtype = Some(*f),
        _ => {}
    });
    if !attacking {
        return None;
    }
    let partner = match subtype {
        Some(filter) => find_safe_permanent(def, |c| {
            c.front().types.contains(Types::CREATURE) && matches(filter, c, P0, Zone::Battlefield)
        })?,
        None => props::GREEN_CREATURE.card,
    };
    let mut opening = bare(def, IN_PLAY, "attack beside another creature to target");
    opening.permanent(P0, partner);
    opening.admit(def, partner);
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::DeclareBlockers),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// Hit a player with two creatures for a trigger that waits for the damage of a token or of a
/// modified creature, which no earlier opening has attack.
fn hit_with_two(def: &'static CardDef, ability: &Ability) -> Option<Opening> {
    let trigger = ability.trigger()?;
    let Subject::A(filter) = trigger.subject else {
        return None;
    };
    if !matches!(trigger.event, TriggerEvent::DealsDamage { .. }) {
        return None;
    }
    let (mut token, mut modified) = (false, false);
    filter.walk(&mut |node| {
        token |= matches!(node, Node::Filter(Filter::Token));
        modified |= matches!(node, Node::Filter(Filter::Modified));
    });
    let mut opening = bare(def, IN_PLAY, "hit a player with two such creatures");
    if modified {
        // "Modified" includes a creature with counters on it (CR 700.9).
        let creature = Permanent::new(props::GREEN_CREATURE.card).counters(CounterKind::PlusOne, 1);
        add_permanent(&mut opening, def, P0, creature);
        add_permanent(&mut opening, def, P0, creature);
    } else if token {
        let soldier = cards_2003::mrd::raise_the_alarm::CARD.tokens[0];
        if partners::matches(filter, P0, &|part| {
            let token = Permanent::token(soldier.name);
            partners::printed(part, token, soldier.front(), Zone::Battlefield)
        }) != Some(true)
        {
            return None;
        }
        // Neither oracle can start with a token on the battlefield, so a spell creates two on
        // player 0's turn before.
        opening.start = opening.start.at(TURN - 2, P0, TurnStep::PrecombatMain);
        opening.cast(def, P0, names::RAISE_THE_ALARM);
    } else {
        return None;
    }
    if permits_exiled(ability) {
        cast_exiled(&mut opening);
    } else {
        opening
            .stimuli
            .push(Stimulus::PassUntil(TURN, TurnStep::EndOfCombat));
    }
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Whether the ability exiles cards and lets player 0 play them.
fn permits_exiled(ability: &Ability) -> bool {
    has_effect(ability, &|e| matches!(e, Effect::Exile(_)))
        && has_effect(ability, &|e| {
            matches!(
                e,
                Effect::PermitCast {
                    player: Players::You,
                    cards: Objects::Those,
                    ..
                } | Effect::PermitCastFreeFor {
                    player: Players::You,
                    cards: Objects::Those,
                    ..
                }
            )
        })
}

/// Put [`FREE_SPELL`] on top of player 0's library, and cast it from exile after combat.
fn cast_exiled(opening: &mut Opening) {
    let setup = &mut opening.start.setup.players[P0.index()];
    setup.library = Vec::leak([&[FREE_SPELL], setup.library].concat());
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::PostcombatMain),
        Stimulus::CastFrom(P0, FREE_SPELL, Zone::Exile),
    ]);
}

/// Cast the card that a combat damage trigger or a trigger at a step exiled.
fn cast_what_a_trigger_exiled(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
) -> Option<Opening> {
    let trigger = ability.trigger()?;
    if !matches!(
        trigger.event,
        TriggerEvent::DealsDamage { .. } | TriggerEvent::Step(_)
    ) || !permits_exiled(ability)
        || def.name == FREE_SPELL
    {
        return None;
    }
    let mut opening = bare(def, place_of(ability), "cast the card a trigger exiled");
    if !play(def, i, ability, &mut opening) {
        return None;
    }
    cast_exiled(&mut opening);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Have a creature other than the source connive, and discard each card it may. A nonland card
/// puts a counter on the creature that connived.
fn connive_with_another(def: &'static CardDef, i: usize, ability: &Ability) -> Option<Opening> {
    let [target] = ability.targets() else {
        return None;
    };
    if !has_effect(ability, &|e| {
        matches!(
            e,
            Effect::Keyword(KeywordEffect::Connive {
                objects: Objects::Target(_),
                ..
            })
        )
    }) {
        return None;
    }
    let creature = find_safe_permanent(def, |c| {
        c.front().types.contains(Types::CREATURE)
            && matches(target.filter, c, P0, Zone::Battlefield)
    })?;
    let mut opening = bare(def, place_of(ability), "another creature connives");
    opening.permanent(P0, creature);
    opening.admit(def, creature);
    if ability.condition().is_some_and(|c| {
        c.any(&|part| {
            matches!(
                part,
                Condition::Compare(Amount::Tally(_, Tally::CreaturesDied, _), ..)
            )
        })
    }) {
        opening.permanent(P0, names::PLAINS);
        opening.permanent(P0, names::PLAINS);
        opening.permanent(P1, props::FLIER.card);
        opening.cast(def, P0, names::GET_LOST);
        opening.aim(P0, props::FLIER.card);
    }
    if !play(def, i, ability, &mut opening) {
        return None;
    }
    opening.aim(P0, creature);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Give each player one more permanent than a trigger has its controller sacrifice, so
/// sacrificing another number of them, or the other player's, leaves a different board.
fn sacrifice_from_several(def: &'static CardDef, i: usize, ability: &Ability) -> Option<Opening> {
    ability.trigger()?;
    let (filter, count) = find(ability, |e| match *e {
        Effect::SacrificeChosen {
            player: Players::You,
            filter,
            count: Amount::Fixed(count @ 1..=3),
            ..
        } => Some((filter, count)),
        _ => None,
    })?;
    let label = format!("sacrifice {count} of several");
    let is_legendary = |name: &str| {
        CARDS.get(name).is_some_and(|c| {
            c.front()
                .supertypes
                .contains(vellum_card::Supertypes::LEGENDARY)
        })
    };
    let token = match partners::candidate(def, filter, &is_legendary) {
        Some((_, permanent)) if permanent.token => permanent.card,
        Some((_, permanent)) => {
            let mut opening = bare(def, place_of(ability), label);
            for seat in [P0, P1] {
                for _ in 0..=count {
                    add_permanent(&mut opening, def, seat, permanent);
                }
            }
            if !play(def, i, ability, &mut opening) {
                return None;
            }
            opening.stimuli.push(Stimulus::Keep);
            return Some(opening);
        }
        None => {
            def.tokens
                .iter()
                .copied()
                .find(|t| matches(filter, t, P0, Zone::Battlefield))?
                .name
        }
    };
    (count == 1)
        .then(|| sacrifice_created_token(def, ability, token, label))
        .flatten()
}

/// As [`sacrifice_from_several`] for one token that `def` creates as it enters. Neither oracle
/// can start with a token on the battlefield, so each player casts another creature that
/// creates one, and player 0 then casts the source and destroys it.
fn sacrifice_created_token(
    def: &'static CardDef,
    ability: &Ability,
    token: &str,
    label: String,
) -> Option<Opening> {
    let creates = |card: &CardDef| {
        card.front().abilities.iter().any(|a| {
            place_of(a) == Place::Hand
                && a.trigger().is_some()
                && has_effect(a, &|e| {
                    matches!(e.created_tokens(), Some((Players::You, t, _)) if t.name == token)
                })
        })
    };
    let destroyed = ability.trigger().is_some_and(|t| {
        matches!(t.subject, Subject::This)
            && matches!(t.event, TriggerEvent::Dies | TriggerEvent::Leaves)
    });
    if !destroyed || !creates(def) {
        return None;
    }
    let maker = CARDS
        .cards()
        .iter()
        .copied()
        .find(|card| {
            card.name != def.name
                && card.faces.len() == 1
                && card.front().abilities.len() == 1
                && card.front().cost.mana_value() <= 3
                && creates(card)
        })
        .or_else(|| {
            (!def
                .front()
                .supertypes
                .contains(vellum_card::Supertypes::LEGENDARY)
                && def.front().cost.mana_value() <= 3)
                .then_some(def)
        })?;
    let mut opening = bare(def, Place::Hand, label);
    if maker.name != def.name {
        opening.start = opening.start.at(TURN - 1, P1, TurnStep::PrecombatMain);
        add_mana_lands(&mut opening, P1, maker.front().cost);
        opening.cast(def, P1, maker.name);
        opening
            .stimuli
            .push(Stimulus::PassUntil(TURN, TurnStep::PrecombatMain));
    }
    add_mana_lands(&mut opening, P0, maker.front().cost);
    opening.cast(def, P0, maker.name);
    add_mana_lands(&mut opening, P0, def.front().cost);
    opening.cast(def, P0, def.name);
    opening.permanent(P0, names::PLAINS);
    opening.permanent(P0, names::PLAINS);
    opening.cast(def, P0, names::GET_LOST);
    opening.aim(P0, def.name);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Draw a card and then choose from a hand with nothing to choose, while the other player's
/// hand has a card that the filter accepts.
fn choose_after_a_draw(def: &'static CardDef, i: usize, ability: &Ability) -> Option<Opening> {
    if !has_effect(ability, &|e| matches!(e, Effect::Draw { .. }))
        || has_effect(ability, &always_shuffles)
    {
        return None;
    }
    let filter = find(ability, |e| match *e {
        Effect::Choose {
            player: Players::You,
            among:
                Objects::InZoneOf {
                    zone: Zone::Hand,
                    players: Players::You,
                    filter,
                },
            ..
        } if filter != Filter::Any => Some(filter),
        _ => None,
    })?;
    let fits = |card: &str, player| {
        CARDS
            .get(card)
            .is_some_and(|c| matches(filter, c, player, Zone::Hand))
    };
    let pool = [
        props::SORCERY.card,
        props::VANILLA.card,
        props::ARTIFACT.card,
        names::PLAINS,
    ];
    let misses: Vec<_> = pool
        .into_iter()
        .filter(|&c| c != def.name && !fits(c, P0))
        .collect();
    let hit = pool.into_iter().find(|&c| c != def.name && fits(c, P1))?;
    if misses.is_empty() {
        return None;
    }
    let mut opening = bare(
        def,
        place_of(ability),
        "choose from a hand without a match after drawing",
    );
    let [mine, theirs] = &mut opening.start.setup.players[..2] else {
        return None;
    };
    mine.hand = if place_of(ability) == Place::Hand {
        Vec::leak(vec![def.name])
    } else {
        &[]
    };
    mine.library = Vec::leak(misses.into_iter().cycle().take(12).collect());
    theirs.hand = Vec::leak(vec![hit]);
    if !play(def, i, ability, &mut opening) {
        return None;
    }
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}
