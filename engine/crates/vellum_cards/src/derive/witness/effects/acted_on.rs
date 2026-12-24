//! Openings that tell an instruction about one object from the same instruction about another:
//! "target creature" from the source of the ability, and "this creature" from the permanent it is
//! attached to, which for a creature is nothing.
//!
//! Each puts the object the card means in a state the instruction changes: tapped where it is
//! untapped, about to be destroyed where it is regenerated, large enough to survive where it
//! shrinks. The other object then ends the scenario in another state, or the same instruction
//! does nothing.

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, Comparison, Condition, CostAction, CostPart,
    CounterKind, Effect, Filter, Modification, Node, Objects, Players, Subject, Subtype,
    TargetKind, TriggerEvent, TurnPoint, TurnStep, Types,
};
use vellum_engine::Zone;
use vellum_scenario::{Action, P0, P1, Permanent};
use vellum_scenario_types::{ME, THEM};

use super::apart::{IN_PLAY, bare, place_of, play};
use super::has_effect;
use super::sequences::add_mana_lands;
use super::sequences_board::ensure_tapped;
use super::temporary::{keep, supply_costs};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN, early, partners};
use crate::derive::recipe::{Opening, cast_partner, matches, players};
use crate::derive::witness::damage::add_permanent;
use crate::{CARDS, names, props};

pub(super) fn openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let front = def.front();
    for (i, ability) in front.abilities.iter().enumerate() {
        act_on_another(def, i, ability, out);
        out.extend(keep_a_target_tapped(def, ability));
        out.extend(untap_the_source(def, i, ability));
        out.extend(regenerate_with_a_payment(def, i, ability));
        out.extend(sacrificed_by_its_state(def, ability));
        out.extend(counter_a_bolt(def, ability));
        out.extend(spare_an_aura(def, i, ability));
        aura_helps_its_creature(def, i, ability, false, out);
    }
    for (i, ability) in front.grants.iter().enumerate() {
        aura_helps_its_creature(def, i, ability, true, out);
    }
}

fn is_aura(def: &CardDef) -> bool {
    def.front()
        .subtypes
        .read(&Words::NONE)
        .contains(Subtype::Aura)
}

/// Destroy every creature, so that a regeneration shield shows.
fn sweep(def: &'static CardDef, opening: &mut Opening) {
    for _ in 0..4 {
        opening.permanent(P0, names::PLAINS);
    }
    opening.cast(def, P0, names::DAY_OF_JUDGMENT);
}

fn untaps_the_source(ability: &Ability) -> bool {
    has_effect(ability, &|e| matches!(e, Effect::Untap(Objects::This)))
}

/// What a change by an amount read from an object reads: whether that is the source, and
/// whether it is a number of counters.
#[derive(Default)]
struct Reads {
    source_counters: bool,
    lowers_by_an_amount: bool,
    /// The permanents whose number is the amount.
    counted: Option<Filter>,
    lowers: u8,
}

fn reads(ability: &Ability) -> Reads {
    let found = std::cell::RefCell::new(Reads::default());
    has_effect(ability, &|e| {
        let Effect::Modify {
            objects: Objects::Target(_),
            modifications,
            ..
        } = *e
        else {
            return false;
        };
        let mut found = found.borrow_mut();
        for m in modifications {
            match *m {
                Modification::ModifyPt(_, t) if t < 0 => found.lowers = t.unsigned_abs(),
                Modification::ModifyPtBy { power, signs, .. } => {
                    found.source_counters |=
                        matches!(power, Amount::Counters(Objects::This, CounterKind::PlusOne));
                    found.lowers_by_an_amount |= signs.lowers_power();
                    if let Amount::Count(Objects::All {
                        zone: Zone::Battlefield,
                        filter,
                    }) = power
                    {
                        found.counted = Some(*filter);
                    }
                }
                _ => {}
            }
        }
        false
    });
    found.into_inner()
}

/// Act on a target other than the source where the ordinary boards have no good one: a target
/// with a counter on it, a basic land to untap, a creature that survives a loss of toughness
/// paid for with a sacrifice or read from the board, and a permanent of your own to return.
fn act_on_another(def: &'static CardDef, i: usize, ability: &Ability, out: &mut Vec<Opening>) {
    let [target] = ability.targets() else {
        return;
    };
    if target.kind != TargetKind::Permanent {
        return;
    }
    let mut countered = false;
    let mut basic = false;
    target.filter.walk(&mut |node| {
        countered |= matches!(node, Node::Filter(Filter::WithCounter(Some(_))));
        basic |= matches!(node, Node::Filter(Filter::Supertypes(_)));
    });
    let activated = ability.kind() == AbilityKind::Activated;
    let untaps = has_effect(ability, &|e| matches!(e, Effect::Untap(Objects::Target(_))));
    let regenerates = has_effect(ability, &|e| {
        matches!(e, Effect::Regenerate(Objects::Target(_)))
    });
    let returns = has_effect(ability, &|e| {
        matches!(e, Effect::ReturnToHand(Objects::Target(_)))
    }) && matches!(target.filter, Filter::Whose(&Players::You));
    let pays = ability
        .cost()
        .parts()
        .iter()
        .any(|p| matches!(p, CostPart::Chosen(CostAction::Sacrifice, _)));
    let reads = reads(ability);
    let wanted = activated && (countered || untaps && basic || returns)
        || reads.source_counters
        || reads.lowers_by_an_amount
        || reads.lowers > 0 && pays;
    if !wanted {
        return;
    }
    let lowers = reads.lowers_by_an_amount || reads.lowers > 0;
    let ancients = Permanent::new(names::INDOMITABLE_ANCIENTS);
    let creature = Permanent::new(props::GREEN_CREATURE.card);
    let raised = creature.counters(CounterKind::PlusOne, 1);
    let fits = |permanent: Permanent, seat| {
        permanent.card != def.name
            && CARDS.get(permanent.card).is_some_and(|card| {
                partners::matches(target.filter, seat, &|part| match part {
                    Filter::WithCounter(None | Some(CounterKind::PlusOne)) => {
                        Some(permanent.counters.is_some())
                    }
                    part => partners::printed(part, permanent, card.front(), Zone::Battlefield),
                }) == Some(true)
            })
    };
    let choices: &[Permanent] = if lowers {
        &[ancients]
    } else if basic {
        &[Permanent::new(names::FOREST), creature]
    } else {
        &[creature, raised]
    };
    // An opponent's creature shows a change of control, and your own is as good otherwise. A land
    // is yours, for its mana.
    let seats = if basic { [P0, P1] } else { [P1, P0] };
    let Some((seat, permanent)) = choices
        .iter()
        .flat_map(|&p| seats.map(|seat| (seat, p)))
        .find(|&(seat, p)| fits(p, seat))
        .or_else(|| partners::candidate(def, target.filter, &|_| false))
    else {
        return;
    };
    let mut opening = bare(def, place_of(ability), "act on another permanent");
    // A creature with toughness 0, as one with graft is, starts without the counters it would
    // enter with.
    if reads.source_counters || def.front().toughness == Some(0) {
        let setup = &mut opening.start.setup.players[P0.index()];
        let mut board = setup.permanents.to_vec();
        for p in board.iter_mut().filter(|p| p.card == def.name) {
            *p = p.counters(CounterKind::PlusOne, 2);
        }
        setup.permanents = Vec::leak(board);
    }
    add_permanent(&mut opening, def, seat, permanent);
    // One more than the mana for the spell needs, so that no two kinds of land are as many.
    if let Some((seat, counted)) = reads
        .counted
        .and_then(|filter| partners::candidate(def, filter, &|_| false))
    {
        add_permanent(&mut opening, def, seat, counted);
    }
    if untaps {
        ensure_tapped(&mut opening, seat, permanent.card);
    }
    if !supply_costs(def, ability, &mut opening) || !play(def, i, ability, &mut opening) {
        return;
    }
    opening.aim(P0, permanent.card);
    if regenerates {
        sweep(def, &mut opening);
    }
    // A scenario's end may leave out which lands are tapped, so the Forest, the only source of
    // green mana, pays for a spell.
    if untaps && permanent.card == names::FOREST && def.name != names::GIANT_GROWTH {
        opening.cast(def, P0, names::GIANT_GROWTH);
    }
    keep(ability, opening, out);
}

/// "Target creature an opponent controls doesn't untap during its controller's next untap
/// step", from a trigger on casting a spell: the creature is tapped, and the opponent's untap
/// step passes.
fn keep_a_target_tapped(def: &'static CardDef, ability: &Ability) -> Option<Opening> {
    let trigger = ability.trigger()?;
    let [target] = ability.targets() else {
        return None;
    };
    let Subject::A(filter) = trigger.subject else {
        return None;
    };
    let creature = props::GREEN_CREATURE.card;
    if trigger.event != TriggerEvent::Casts
        || !players(trigger.whose).contains(&P0)
        || !has_effect(ability, &|e| {
            matches!(e, Effect::SkipNextUntap(Objects::Target(_)))
        })
        || !matches(target.filter, CARDS.get(creature)?, P1, Zone::Battlefield)
    {
        return None;
    }
    let spell = cast_partner(def, P0, filter, Zone::Stack)?;
    let mut opening = bare(def, IN_PLAY, "keep a tapped creature from untapping");
    add_permanent(&mut opening, def, P1, Permanent::new(creature));
    ensure_tapped(&mut opening, P1, creature);
    add_mana_lands(&mut opening, P0, CARDS.get(spell)?.front().cost);
    opening.cast(def, P0, spell);
    opening.aim(P0, creature);
    opening.stimuli.extend([
        Stimulus::PassUntil(LAST_TURN, TurnStep::Upkeep),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// Untap the tapped source with its own ability. A scenario's end counts a player's tapped mana
/// sources without saying which they are, so a source that taps for mana then uses another
/// ability that taps it.
fn untap_the_source(def: &'static CardDef, i: usize, ability: &Ability) -> Option<Opening> {
    if ability.kind() != AbilityKind::Activated
        || !untaps_the_source(ability)
        || ability
            .cost()
            .parts()
            .iter()
            .any(|p| matches!(p, CostPart::This(_)))
    {
        return None;
    }
    let mut opening = bare(def, IN_PLAY, "untap the tapped source with its ability");
    ensure_tapped(&mut opening, P0, def.name);
    if let Some(Condition::During { turn, point }) = ability.condition()
        && let TurnPoint::Step(step) = point
    {
        if turn.is_some_and(|whose| !players(whose).contains(&P0)) {
            return None;
        }
        if *step < TurnStep::PrecombatMain {
            opening.start = opening.start.at(TURN - 1, P1, TurnStep::End);
            opening.stimuli.clear();
        }
        opening.stimuli.push(Stimulus::PassUntil(TURN, *step));
    }
    if !supply_costs(def, ability, &mut opening) || !play(def, i, ability, &mut opening) {
        return None;
    }
    let abilities = def.front().abilities;
    if abilities.iter().any(|a| a.kind() == AbilityKind::Mana) {
        let (again, next) = abilities.iter().enumerate().find(|(_, a)| {
            a.kind() == AbilityKind::Activated
                && a.targets().is_empty()
                && a.cost().parts().contains(&CostPart::TAP)
        })?;
        if !play(def, again, next, &mut opening) {
            return None;
        }
    }
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// "Sacrifice a creature: Regenerate this creature", with a creature to sacrifice, and then
/// destroy every creature.
fn regenerate_with_a_payment(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
) -> Option<Opening> {
    let pays = ability
        .cost()
        .parts()
        .iter()
        .any(|p| matches!(p, CostPart::Chosen(..)));
    if ability.kind() != AbilityKind::Activated
        || !pays
        || !has_effect(ability, &|e| matches!(e, Effect::Regenerate(Objects::This)))
    {
        return None;
    }
    let mut opening = bare(def, IN_PLAY, "pay to regenerate then sweep");
    // The upkeep of a card that starts early may take what is to pay for the ability.
    if early(def, IN_PLAY) && !supply_costs(def, ability, &mut opening) {
        return None;
    }
    if !supply_costs(def, ability, &mut opening) || !play(def, i, ability, &mut opening) {
        return None;
    }
    sweep(def, &mut opening);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// "When you control a Dwarf, sacrifice this creature" ([CR 603.8]): control one.
///
/// [CR 603.8]: https://yawgatog.com/resources/magic-rules/#R6038
fn sacrificed_by_its_state(def: &'static CardDef, ability: &Ability) -> Option<Opening> {
    let TriggerEvent::State(Condition::Compare(
        Amount::Count(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )) = ability.trigger()?.event
    else {
        return None;
    };
    if !has_effect(ability, &|e| matches!(e, Effect::Sacrifice(Objects::This))) {
        return None;
    }
    let cause = cast_partner(def, P0, *filter, Zone::Battlefield)?;
    let mut opening = bare(
        def,
        IN_PLAY,
        "meet the condition that sacrifices the source",
    );
    add_mana_lands(&mut opening, P0, CARDS.get(cause)?.front().cost);
    opening.cast(def, P0, cause);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Counter a Lightning Bolt aimed at a player with a spell that counters instants and leaves
/// the sorceries and creature spells of the ordinary openings alone.
fn counter_a_bolt(def: &'static CardDef, ability: &Ability) -> Option<Opening> {
    let specs = std::iter::once(ability.targets())
        .chain(
            ability
                .modes()
                .into_iter()
                .flat_map(|m| m.modes)
                .map(|m| m.targets),
        )
        .filter_map(|targets| match targets {
            [spec] if spec.kind == TargetKind::Spell => Some(spec.filter),
            _ => None,
        })
        .collect::<Vec<_>>();
    let accepts = |filter, name: &str| {
        CARDS
            .get(name)
            .is_some_and(|card| matches(filter, card, P1, Zone::Stack))
    };
    let counters = ability
        .data_effects()
        .any(|effect| effect.any(&|e| matches!(e, Effect::Counter(Objects::Target(_)))));
    if ability.kind() != AbilityKind::Spell
        || !counters
        || def.name == names::LIGHTNING_BOLT
        || !specs.iter().any(|&filter| {
            accepts(filter, names::LIGHTNING_BOLT)
                && !accepts(filter, props::SORCERY.card)
                && !accepts(filter, props::VANILLA.card)
        })
    {
        return None;
    }
    let mut opening = bare(def, Place::Hand, "counter a spell aimed at you");
    opening.start = opening.start.at(TURN + 1, P1, TurnStep::PrecombatMain);
    add_mana_lands(&mut opening, P0, def.front().cost);
    opening.permanent(P1, names::MOUNTAIN);
    opening.cast(def, P1, names::LIGHTNING_BOLT);
    opening.stimuli.extend([
        Stimulus::Aim(THEM.targets_player(ME)),
        Stimulus::TryRespond(P0, Action::cast(P0, def.name)),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// Enchant a tapped creature and untap it, or enchant one and regenerate it before a sweep, with
/// an ability of the Aura or one it grants. "Enchanted creature" and "this Aura" then differ.
fn aura_helps_its_creature(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
    granted: bool,
    out: &mut Vec<Opening>,
) {
    let whom = if granted {
        Objects::This
    } else {
        Objects::AttachedTo
    };
    let untaps = has_effect(ability, &|e| matches!(*e, Effect::Untap(o) if o == whom));
    let regenerates = has_effect(
        ability,
        &|e| matches!(*e, Effect::Regenerate(o) if o == whom),
    );
    let pays = ability
        .cost()
        .parts()
        .iter()
        .any(|p| matches!(p, CostPart::Chosen(..)));
    if ability.kind() != AbilityKind::Activated
        || !is_aura(def)
        || !(untaps || regenerates && pays)
        || def.front().types.contains(Types::CREATURE)
    {
        return;
    }
    let Ok(index) = u8::try_from(i) else {
        return;
    };
    let wearer = props::GREEN_CREATURE.card;
    let mut opening = bare(def, Place::Hand, "help the enchanted creature");
    opening.permanent(P0, wearer);
    if untaps {
        ensure_tapped(&mut opening, P0, wearer);
    }
    add_mana_lands(&mut opening, P0, def.front().cost);
    add_mana_lands(&mut opening, P0, ability.cost().mana);
    if !supply_costs(def, ability, &mut opening) {
        return;
    }
    opening.cast(def, P0, def.name);
    opening.aim(P0, wearer);
    opening.stimuli.push(Stimulus::Try(if granted {
        Action::activate_granted(P0, wearer, index)
    } else {
        Action::activate(P0, def.name, index)
    }));
    if regenerates {
        sweep(def, &mut opening);
    }
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// "Destroy all non-Aura enchantments" beside an Aura on a creature, which stays.
fn spare_an_aura(def: &'static CardDef, i: usize, ability: &Ability) -> Option<Opening> {
    let spares = has_effect(ability, &|e| {
        let Effect::Destroy {
            objects:
                Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                },
            ..
        } = *e
        else {
            return false;
        };
        let mut found = false;
        filter.walk(&mut |node| {
            if let Node::Filter(Filter::Not(Filter::SubtypeWord(word))) = node {
                found |= Filter::SubtypeWord(*word) == Filter::Subtype(Subtype::Aura);
            }
        });
        found
    });
    if !spares || def.name == names::HOLY_STRENGTH {
        return None;
    }
    let creature = props::GREEN_CREATURE.card;
    let mut opening = bare(def, place_of(ability), "spare an Aura on a creature");
    opening.permanent(P0, creature);
    opening.permanent(P0, names::PLAINS);
    opening.cast(def, P0, names::HOLY_STRENGTH);
    opening.aim(P0, creature);
    if !play(def, i, ability, &mut opening) {
        return None;
    }
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}
