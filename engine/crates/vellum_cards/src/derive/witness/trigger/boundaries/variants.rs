//! Openings in which a trigger and its nearest neighbour play differently: several deaths at
//! once, a host that leaves without dying, a discard that is no cycling, an attack by exactly
//! the number of creatures a trigger asks for, and an equipped creature that stays back.
//!
//! The generator plays these after every other opening. A scenario number may already identify
//! an exported play in an oracle report.

use vellum_card::{
    Ability, Amount, CardDef, Comparison, Condition, CounterKind, Declared, Face, FaceIx, Filter,
    Modification, Objects, Players, Subject, Subtype, Trigger, TriggerEvent, TurnStep, Types, Zone,
};
use vellum_scenario::P0;
use vellum_scenario_types::ME;

use super::super::attached;
use super::super::events::{add_mana_for, has_subtype};
use super::{clear_opposing_permanents, counts_desert, declare, source_counters, stop_at};
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::derive::recipe::{self, Opening, cast_partner, source_name};
use crate::{CARDS, names, props};

pub(in crate::derive) fn variant_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        for ability in face.abilities {
            if let Some(t) = ability.trigger()
                && !t.delayed
                && ability.zones().contains(Zone::Battlefield)
            {
                trigger(def, place, face, ability, t, &mut out);
            }
        }
        if face.grants.iter().any(|a| {
            a.trigger().is_some_and(|t| {
                t.event == TriggerEvent::AttacksWith(Declared::ALONE)
                    && matches!(t.subject, Subject::This)
            })
        }) {
            attacks_beside_host(def, place, face, &mut out);
        }
    }
    out
}

fn trigger(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    ability: &Ability,
    t: &Trigger,
    out: &mut Vec<Opening>,
) {
    let aura = has_subtype(face, Subtype::Aura);
    match (t.event, t.subject) {
        (TriggerEvent::Dies, Subject::A(filter) | Subject::Another(filter)) => {
            deaths(def, place, face, ability, t, filter, out);
        }
        (TriggerEvent::Dies, Subject::AttachedTo) if aura => host_leaves(def, face, out),
        (TriggerEvent::Cycles, Subject::A(_)) if aura => discards(def, place, face, out),
        (TriggerEvent::PlayerAttacks(declared), Subject::A(filter)) if t.whose == Players::You => {
            attack_counts(def, place, declared, filter, out);
        }
        (TriggerEvent::Attacks, Subject::This) => {
            if let Some(condition) = ability.condition() {
                attack_beside(def, place, condition, out);
            }
        }
        (TriggerEvent::Enters, Subject::Another(Filter::Types(Types::CREATURE)))
            if face.types.contains(Types::LAND) =>
        {
            enters_as_a_creature(def, out);
        }
        (TriggerEvent::Enters, Subject::This)
            if aura && ability.condition().is_some_and(counts_desert) =>
        {
            enchant_with_a_desert(def, out);
        }
        _ => {}
    }
}

/// "Whenever one or more other creatures die": two of them at once, and one of your own. A
/// trigger on each creature, or only on an opponent's, plays differently. For "whenever another
/// modified creature you control dies" the source itself dies with a counter on it.
fn deaths(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    ability: &Ability,
    t: &Trigger,
    filter: Filter,
    out: &mut Vec<Opening>,
) {
    let mine = props::GREEN_CREATURE.card;
    let creature = face.types.contains(Types::CREATURE);
    let another = matches!(t.subject, Subject::Another(_));
    let accepted = CARDS
        .get(mine)
        .is_some_and(|card| recipe::matches(filter, card, P0, Zone::Battlefield));
    if t.batched && accepted && !ability.is_once_each_turn() && def.name != names::PYROCLASM {
        // Pyroclasm deals 2 damage to each creature, which the source has to survive.
        let mut opening = Opening::new(def, place, "destroy two of your creatures at once");
        let short = face.toughness.map_or(0, |toughness| 3 - toughness);
        if let Ok(more @ 1..) = u8::try_from(short) {
            source_counters(def, &mut opening, CounterKind::PlusOne, more);
        }
        opening.permanent(P0, mine);
        opening.permanent(P0, props::VANILLA.card);
        opening.cast(def, P0, names::PYROCLASM);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
    if t.batched && accepted && another && t.whose == Players::EachPlayer {
        let mut opening = Opening::new(def, place, "destroy a creature of your own");
        opening.permanent(P0, mine);
        opening.cast(def, P0, names::GET_LOST);
        opening.aim(P0, mine);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
    let Filter::All(parts) = filter else { return };
    let modified = parts
        .iter()
        .any(|part| matches!(part, Filter::Modified | Filter::WithCounter(None)));
    if creature && another && modified {
        // A creature spell waits under the removal spell. A trigger on the source's own death
        // would do nothing to the source, but it would resolve in place of the creature spell.
        let mut opening = Opening::new(
            def,
            place,
            "destroy the modified source above a creature spell",
        );
        source_counters(def, &mut opening, CounterKind::PlusOne, 1);
        opening.hand(P0, names::GET_LOST);
        opening.admit(def, names::GET_LOST);
        opening.cast(def, P0, props::VANILLA.card);
        opening
            .stimuli
            .push(Stimulus::TryRespond(P0, ME.casts(names::GET_LOST)));
        // A script names an adventurer card on the battlefield by both of its names.
        let source = if place == Place::Battlefield(FaceIx::FRONT) {
            def.name
        } else {
            source_name(def, place)
        };
        opening.aim(P0, source);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// "Enchanted creature gets -4/-4. When enchanted creature dies": the usual host dies at once.
/// Wall of Stone, a 0/8, survives the Aura and returns to its owner's hand.
fn host_leaves(def: &'static CardDef, face: &Face, out: &mut Vec<Opening>) {
    let shrinks = face
        .abilities
        .iter()
        .filter_map(Ability::layer)
        .filter(|layer| layer.affected == Objects::AttachedTo)
        .flat_map(|layer| layer.modifications)
        .any(|m| matches!(m, Modification::ModifyPt(_, -7..=-2)));
    if !shrinks {
        return;
    }
    let host = names::WALL_OF_STONE;
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "return the enchanted creature to its owner's hand",
    );
    opening.permanent(P0, host);
    opening.admit(def, host);
    add_mana_for(&mut opening, P0, def.name, 1);
    opening.cast(def, P0, def.name);
    opening.aim(P0, host);
    opening.cast(def, P0, names::BOOMERANG);
    opening.aim(P0, host);
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// "Whenever a player cycles a card" on an Aura: a discard that is no cycling, and a cycled
/// card that is no creature.
fn discards(def: &'static CardDef, place: Place, face: &Face, out: &mut Vec<Opening>) {
    let looter = names::JACE_VRYNS_PRODIGY;
    if let Some(mut opening) = attached(def, place, face, "discard without cycling while attached")
    {
        opening.permanent(P0, looter);
        opening.admit(def, looter);
        opening
            .stimuli
            .extend([Stimulus::Try(ME.activates(looter, 0)), Stimulus::Keep]);
        out.push(opening);
    }
    let cycled = names::IRON_WILL;
    if let Some(mut opening) = attached(def, place, face, "cycle an instant while attached") {
        opening.hand(P0, cycled);
        opening.admit(def, cycled);
        opening.permanent(P0, names::ISLAND);
        opening.permanent(P0, names::ISLAND);
        opening
            .stimuli
            .extend([Stimulus::Try(ME.activates(cycled, 1)), Stimulus::Keep]);
        out.push(opening);
    }
}

/// "Whenever you attack with three or more creatures": exactly three. The usual plays choose
/// attackers one by one and can stop before the third. For "two or more creatures with flying",
/// three with flying tell "at least two" from "exactly two".
fn attack_counts(
    def: &'static CardDef,
    place: Place,
    declared: Declared,
    filter: Filter,
    out: &mut Vec<Opening>,
) {
    if declared.is_exact() || declared.number() < 2 {
        return;
    }
    let accepts = |name: &str| {
        name != def.name
            && CARDS
                .get(name)
                .is_some_and(|card| recipe::matches(filter, card, P0, Zone::Battlefield))
    };
    let ordinary = [
        props::VANILLA.card,
        props::GREEN_CREATURE.card,
        props::GREEN_WHITE_CREATURE.card,
        props::FLIER.card,
    ];
    let attackers: Vec<&'static str> = ordinary
        .into_iter()
        .chain([props::COLORLESS_CREATURE.card, names::WIND_DRAKE])
        .filter(|name| accepts(name))
        .collect();
    let n = usize::from(declared.number());
    let restricted = ordinary.iter().any(|name| !accepts(name));
    for (count, wanted) in [(n, n > 2), (n + 1, restricted)] {
        let Some(group) = attackers.get(..count).filter(|_| wanted) else {
            continue;
        };
        let label = format!("attack with exactly {count} matching creatures");
        let mut opening = declare(def, place, &label, group);
        for &card in group {
            opening.permanent(P0, card);
            opening.admit(def, card);
        }
        stop_at(&mut opening, TurnStep::DeclareAttackers);
        out.push(opening);
    }
}

/// "Whenever this creature attacks while you control a Dinosaur": attack beside the only
/// Dinosaur in the game. A creature with enough power for the condition is
/// [`super::powerful_creature`]'s.
fn attack_beside(
    def: &'static CardDef,
    place: Place,
    condition: &Condition,
    out: &mut Vec<Opening>,
) {
    let Condition::Compare(
        Amount::Count(Objects::All {
            zone: Zone::Battlefield,
            filter: filter @ Filter::All(parts),
        }),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ) = condition
    else {
        return;
    };
    let subtype = parts
        .iter()
        .any(|part| matches!(part, Filter::SubtypeWord(_)));
    if !subtype
        || !parts.iter().any(|part| {
            matches!(
                part,
                Filter::Whose(Players::You | Players::YouAnd(Players::EachTeammate))
            )
        })
    {
        return;
    }
    let Some(partner) = cast_partner(def, P0, *filter, Zone::Battlefield) else {
        return;
    };
    let source = source_name(def, place);
    let mut opening = declare(
        def,
        place,
        "attack beside the only matching permanent",
        &[source],
    );
    opening.permanent(P0, partner);
    opening.admit(def, partner);
    stop_at(&mut opening, TurnStep::DeclareAttackers);
    out.push(opening);
}

/// "Whenever another creature enters" on a land: Nature's Revolt makes the land a creature as it
/// enters. A trigger on its own arrival would stop its controller from casting a creature next.
fn enters_as_a_creature(def: &'static CardDef, out: &mut Vec<Opening>) {
    let mut opening = Opening::new(def, Place::Hand, "enter as a creature");
    opening.permanent(P0, names::NATURES_REVOLT);
    opening.admit(def, names::NATURES_REVOLT);
    opening.stimuli.push(Stimulus::Try(ME.plays(def.name)));
    opening.cast(def, P0, props::VANILLA.card);
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// "When this Aura enters, if you control a Desert or there is a Desert card in your
/// graveyard": a Desert in each place alone.
fn enchant_with_a_desert(def: &'static CardDef, out: &mut Vec<Opening>) {
    let land = names::SUNSCORCHED_DESERT;
    for board in [true, false] {
        let label = if board {
            "enchant a creature controlling the only Desert"
        } else {
            "enchant a creature with the only Desert in the graveyard"
        };
        let mut opening = Opening::new(def, Place::Hand, label);
        if board {
            opening.permanent(P0, land);
        } else {
            let mine = &mut opening.start.setup.players[P0.index()];
            mine.graveyard = Vec::leak([mine.graveyard, &[land]].concat());
        }
        opening.admit(def, land);
        opening.cast(def, P0, def.name);
        opening.aim(P0, props::FLIER.card);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// "Equipped creature has 'Whenever this creature attacks alone'": another creature attacks
/// alone while the equipped one stays back, and then both attack.
fn attacks_beside_host(def: &'static CardDef, place: Place, face: &Face, out: &mut Vec<Opening>) {
    let host = props::GREEN_CREATURE.card;
    let other = props::VANILLA.card;
    for (label, host_attacks) in [
        ("attack alone beside the equipped creature", false),
        ("attack with the equipped creature and another", true),
    ] {
        let Some(mut opening) = attached(def, place, face, label) else {
            continue;
        };
        opening.permanent(P0, other);
        clear_opposing_permanents(&mut opening.start);
        opening
            .stimuli
            .push(Stimulus::PassUntil(TURN, TurnStep::BeginningOfCombat));
        if host_attacks {
            opening.stimuli.push(Stimulus::Act(ME.attacks_with(host)));
        }
        opening.stimuli.push(Stimulus::Act(ME.attacks_with(other)));
        stop_at(&mut opening, TurnStep::DeclareAttackers);
        out.push(opening);
    }
}
