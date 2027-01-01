//! Near misses that cause a trigger's event with an object its subject refuses, or that keep
//! the event and its subject while one other part of the trigger changes.

use vellum_card::{
    Ability, CardDef, Condition, CounterKind, DealtTo, Face, FaceIx, Filter, Objects, Players,
    Recipients, Subject, Subtype, Tally, TargetKind, Trigger, TriggerEvent, TurnStep, Types, Zone,
};
use vellum_scenario::{Action, P0, P1, Permanent};
use vellum_scenario_types::{ME, THEM};

use super::super::contrasts::power_filter;
use super::super::cycle_cards;
use super::super::events::{add_mana_for, has_subtype, with_targets};
use super::super::{attached, filtered_departure};
use super::{declare, land_type, push_permanent, stop_at, tallies};
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, partners};
use crate::derive::recipe::{self, Opening, cast_partner, players, source_name};
use crate::{names, props};

/// Only another creature deals the combat damage. The defending player holds enough cards for
/// a discard to show, and the attacker's controller holds a card that the effect of the
/// trigger can put onto the battlefield.
fn another_hits(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    let attacker = props::GREEN_CREATURE.card;
    let mut opening = declare(
        def,
        place,
        "stay back while another creature hits",
        &[attacker],
    );
    opening.permanent(P0, attacker);
    opening.start.setup.players[P1.index()].hand =
        const { &[names::ISLAND, props::VANILLA.card, props::FLIER.card] };
    let mut held = None;
    def.walk(&mut |node| {
        if let vellum_card::Node::Filter(&filter @ Filter::All(parts)) = node
            && parts.contains(&Filter::Types(Types::PERMANENT))
        {
            held = held.or_else(|| cast_partner(def, P0, filter, Zone::Hand));
        }
    });
    if let Some(card) = held {
        opening.hand(P0, card);
        opening.admit(def, card);
    }
    stop_at(&mut opening, TurnStep::EndOfCombat);
    out.push(opening);
}

pub(super) fn subjects(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    ability: &Ability,
    t: &Trigger,
    out: &mut Vec<Opening>,
) {
    let aura = has_subtype(face, Subtype::Aura);
    match (t.event, t.subject) {
        (TriggerEvent::Enters, Subject::This) => {
            entered_before(def, place, face, ability, aura, out);
        }
        (
            TriggerEvent::Enters,
            Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter),
        ) => {
            entering(def, place, face, t, filter, aura, out);
        }
        (TriggerEvent::Casts, Subject::A(filter)) => {
            targeting(def, place, filter, out);
            if aura {
                cast_beside_host(def, place, face, t, filter, out);
            }
        }
        (TriggerEvent::Cycles, _) if aura => {
            for player in [P0, P1] {
                if let Some(mut opening) = attached(def, place, face, "cycle a card while attached")
                {
                    opening.own_turn(player);
                    cycle_cards(def, &mut opening, player, 1);
                    opening.stimuli.push(Stimulus::Keep);
                    out.push(opening);
                }
            }
        }
        (TriggerEvent::Sacrifices, Subject::Another(_))
            if !face.types.contains(Types::CREATURE) =>
        {
            sacrifice_source(def, place, out);
        }
        (TriggerEvent::Dies, Subject::This) if aura => {
            if let Some(mut opening) = attached(def, place, face, "destroy another creature") {
                opening.cast(def, P0, names::GET_LOST);
                opening.aim(P0, props::FLIER.card);
                opening.stimuli.push(Stimulus::Keep);
                out.push(opening);
            }
        }
        (
            TriggerEvent::Dies | TriggerEvent::Leaves,
            Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter),
        ) => departures(def, place, face, t, filter, aura, out),
        (TriggerEvent::BecomesTapped, Subject::A(filter)) => {
            becomes_tapped(def, place, t, filter, out);
        }
        (TriggerEvent::Taps | TriggerEvent::BecomesTappedNotAttacking, Subject::A(_)) => {
            taps(def, place, out);
        }
        (TriggerEvent::TurnedFaceUp, Subject::A(Filter::Any)) => turn_land_up(def, place, out),
        (
            TriggerEvent::DealsDamage {
                to: DealtTo::Player,
                ..
            },
            Subject::AttachedTo,
        ) => {
            if let Some(mut opening) = attached(def, place, face, "hit a player while attached") {
                opening.start.setup.players[P1.index()].permanents = &[];
                stop_at(&mut opening, TurnStep::EndOfCombat);
                out.push(opening);
            }
        }
        (
            TriggerEvent::IsDealtDamage {
                dealing: vellum_card::Dealing::Combat,
                ..
            },
            Subject::This,
        ) if face.types.contains(Types::CREATURE) => {
            let host = props::GREEN_CREATURE.card;
            let mut opening = declare(
                def,
                place,
                "deal combat damage to another creature",
                &[host],
            );
            opening.permanent(P0, host);
            opening.start.setup.players[P1.index()].permanents =
                const { &[Permanent::new(props::VANILLA.card)] };
            stop_at(&mut opening, TurnStep::EndOfCombat);
            out.push(opening);
        }
        (
            TriggerEvent::DealsDamage {
                to: DealtTo::Player,
                ..
            },
            Subject::This,
        ) if face.types.contains(Types::CREATURE) => {
            another_hits(def, place, out);
        }
        (TriggerEvent::Attacks, Subject::This) => attacks(def, place, face, ability, t, out),
        _ => {}
    }
}

/// A land with morph is a creature only while it is face down. Cast it that way, because
/// neither oracle can start with a permanent face down.
fn turn_land_up(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    let card = names::ZOETIC_CAVERN;
    let mut opening = Opening::new(def, place, "turn a land face up");
    opening.hand(P0, card);
    opening.admit(def, card);
    opening.stimuli.extend([
        Stimulus::Try(ME.casts_face(card, FaceIx::DOWN)),
        Stimulus::Try(Action::TurnFaceUp { player: P0, card }),
        Stimulus::Keep,
    ]);
    out.push(opening);
}

/// Dethrone needs a defending player with the most life. An ability of any attack does not.
/// Mentor also needs an attacker with less power.
fn attacks(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    ability: &Ability,
    t: &Trigger,
    out: &mut Vec<Opening>,
) {
    if !face.types.contains(Types::CREATURE) {
        return;
    }
    let source = source_name(def, place);
    if t.whose == Players::MostLife {
        let mut opening = declare(def, place, "attack the player with less life", &[source]);
        opening.start.setup.players[P1.index()].life = 17;
        stop_at(&mut opening, TurnStep::DeclareAttackers);
        out.push(opening);
    } else if !ability.targets().is_empty() {
        // An Ornithopter has no power, and its counter makes it modified.
        let small = props::COLORLESS_CREATURE.card;
        for counters in [0, 1] {
            let mut opening = declare(
                def,
                place,
                if counters == 0 {
                    "attack a player with less life beside a smaller creature"
                } else {
                    "attack a player with less life beside a modified creature"
                },
                &[source, small],
            );
            let mut partner = Permanent::new(small);
            if counters > 0 {
                partner = partner.counters(CounterKind::PlusOne, counters);
            }
            push_permanent(&mut opening, partner);
            opening.start.setup.players[P1.index()].life = 17;
            stop_at(&mut opening, TurnStep::DeclareAttackers);
            out.push(opening);
        }
    }
}

/// Cast the source, then let another permanent enter. "If you cast it" is false of a source
/// that starts on the battlefield, so an earlier land play there shows nothing.
fn entered_before(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    ability: &Ability,
    aura: bool,
    out: &mut Vec<Opening>,
) {
    let condition = ability.condition();
    let life = condition.is_some_and(|c| tallies(c, Tally::LifeLost));
    let cast = condition.is_some_and(|c| {
        matches!(
            c,
            Condition::Cast(Objects::This) | Condition::WasCast(Objects::This)
        )
    });
    if cast || life || (aura && !ability.targets().is_empty()) {
        let mut opening = Opening::new(def, Place::Hand, "cast another creature after the source");
        with_targets(def, Place::Hand, &mut opening, face.abilities);
        // The source's own trigger can take one card out of the graveyard. Leave another.
        for target in ability.targets() {
            if target.kind == TargetKind::GraveyardCard
                && let Some((seat, card)) = partners::pick_graveyard_target(def, target.filter)
            {
                let setup = &mut opening.start.setup.players[seat.index()];
                setup.graveyard = Vec::leak([setup.graveyard, &[card, card]].concat());
                opening.admit(def, card);
            }
        }
        if life {
            opening.cast(def, P0, names::LIGHTNING_BOLT);
            opening.stimuli.push(Stimulus::Aim(ME.targets_player(THEM)));
        }
        add_mana_for(&mut opening, P0, def.name, 1);
        opening.cast(def, P0, def.name);
        // The entering creature is one of the source's own targets when it can be.
        opening.cast(def, P0, props::VANILLA.card);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
    // "Destroy target Aura": the entering permanent is itself the target.
    if ability
        .targets()
        .iter()
        .any(|target| target.filter == Filter::Subtype(Subtype::Aura))
        && def.name != names::PSIONIC_GIFT
    {
        let mut opening = Opening::new(def, place, "cast an Aura beside the source");
        opening.permanent(P0, props::GREEN_CREATURE.card);
        opening.cast(def, P0, names::PSIONIC_GIFT);
        opening.aim(P0, props::GREEN_CREATURE.card);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Another permanent that the subject accepts enters beside legal targets, and for "non-Human
/// creature" a Human does.
fn entering(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    t: &Trigger,
    filter: Filter,
    aura: bool,
    out: &mut Vec<Opening>,
) {
    let ordinary = matches!(filter, Filter::Types(_) | Filter::Any);
    let special = !ordinary && !matches!(t.subject, Subject::A(_));
    if !special && !aura {
        return;
    }
    for &player in players(t.whose) {
        let matching = cast_partner(def, player, filter, Zone::Battlefield);
        let excluded = excluded_subtype(filter)
            .and_then(|filter| cast_partner(def, player, filter, Zone::Battlefield));
        // An artifact creature would also fit a filter of artifacts.
        let wurm = crate::CARDS
            .get(names::CRAW_WURM)
            .filter(|card| {
                matches!(filter, Filter::All(parts) if power_filter(parts))
                    && recipe::matches(filter, card, player, Zone::Battlefield)
            })
            .map(|card| card.name);
        for (card, label) in [
            (matching, "cast a permanent the trigger accepts"),
            (excluded, "cast a creature of the excluded type"),
            (wurm, "cast a powerful creature that is no artifact"),
        ] {
            let Some(card) = card else { continue };
            let opening = if aura {
                attached(def, place, face, label)
            } else {
                Some(Opening::new(def, place, label))
            };
            let Some(mut opening) = opening else { continue };
            with_targets(def, place, &mut opening, face.abilities);
            opening.own_turn(player);
            add_mana_for(&mut opening, player, card, 1);
            opening.cast(def, player, card);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
}

/// `filter` with "non-Human" turned into "Human".
fn excluded_subtype(filter: Filter) -> Option<Filter> {
    let Filter::All(parts) = filter else {
        return None;
    };
    let at = parts
        .iter()
        .position(|part| matches!(part, Filter::Not(Filter::SubtypeWord(_))))?;
    let Filter::Not(inner) = parts[at] else {
        return None;
    };
    let mut parts = parts.to_vec();
    parts[at] = *inner;
    Some(Filter::All(Vec::leak(parts)))
}

/// "Whenever you cast a spell that targets this creature": one spell with a second target, and
/// one that targets a different creature.
fn targeting(def: &'static CardDef, place: Place, filter: Filter, out: &mut Vec<Opening>) {
    let parts = match filter {
        Filter::All(parts) => parts,
        _ => &[filter],
    };
    let found = parts.iter().find_map(|part| match *part {
        Filter::Targets { what, only: false } => Some(what),
        _ => None,
    });
    let mine = props::GREEN_CREATURE.card;
    let Some(Recipients::Permanents(objects)) = found else {
        return;
    };
    // Two targets of which the filter wants only the first, where the pool has such a spell.
    let (spell, targets) = match objects {
        Objects::This => (
            names::COORDINATED_ASSAULT,
            [ME.targets(source_name(def, place)), ME.targets(mine)],
        ),
        Objects::All {
            filter: Filter::All(parts),
            ..
        } if parts.iter().any(|part| {
            matches!(
                part,
                Filter::Whose(Players::You | Players::YouAnd(Players::EachTeammate))
            )
        }) =>
        {
            (
                names::COORDINATED_ASSAULT,
                [ME.targets(mine), ME.targets(props::FLIER.card)],
            )
        }
        Objects::All {
            filter: Filter::Types(Types::CREATURE),
            ..
        } => (
            names::FORKED_BOLT,
            [ME.targets(props::FLIER.card), ME.targets_player(THEM)],
        ),
        _ => return,
    };
    let mut both = Opening::new(def, place, "cast a spell with a second target");
    both.permanent(P0, mine);
    both.cast(def, P0, spell);
    both.stimuli.push(Stimulus::Aim(ME.target_count(2)));
    both.stimuli.extend(targets.map(Stimulus::Aim));
    both.stimuli.push(Stimulus::Keep);
    out.push(both);
    if matches!(objects, Objects::This) {
        let mut other = Opening::new(def, place, "cast a spell that targets another creature");
        other.permanent(P0, mine);
        other.permanent(P0, names::FOREST);
        other.cast(def, P0, names::GIANT_GROWTH);
        other.aim(P0, mine);
        other.stimuli.push(Stimulus::Keep);
        out.push(other);
    }
}

/// "Whenever an opponent casts a creature spell, put a +1/+1 counter on enchanted creature".
fn cast_beside_host(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    t: &Trigger,
    filter: Filter,
    out: &mut Vec<Opening>,
) {
    for &player in players(t.whose) {
        let Some(card) = cast_partner(def, player, filter, Zone::Stack) else {
            continue;
        };
        let Some(mut opening) = attached(def, place, face, "cast a matching spell while attached")
        else {
            continue;
        };
        opening.own_turn(player);
        add_mana_for(&mut opening, player, card, 1);
        opening.cast(def, player, card);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// "Whenever you sacrifice another permanent": Drinker of Sorrow makes its controller
/// sacrifice a permanent, which can be the source.
fn sacrifice_source(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    let drinker = names::DRINKER_OF_SORROW;
    let mut opening = declare(def, place, "sacrifice the source itself", &[drinker]);
    opening.permanent(P0, drinker);
    opening.admit(def, drinker);
    stop_at(&mut opening, TurnStep::EndOfCombat);
    out.push(opening);
}

/// Deaths and departures that the earlier plays miss: the source itself for "another", a
/// permanent that is no creature for "another permanent", a creature of an excluded type, one
/// with the counter the filter asks for, and any creature beside an attached Aura.
fn departures(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    t: &Trigger,
    filter: Filter,
    aura: bool,
    out: &mut Vec<Opening>,
) {
    let mine = props::GREEN_CREATURE.card;
    let died = t.event == TriggerEvent::Dies;
    if aura {
        for spell in [names::GET_LOST, names::BOOMERANG] {
            if let Some(mut opening) = attached(
                def,
                place,
                face,
                "remove a creature while attached to another",
            ) {
                opening.cast(def, P0, spell);
                opening.aim(P0, props::FLIER.card);
                opening.stimuli.push(Stimulus::Keep);
                out.push(opening);
            }
        }
        return;
    }
    if died && !matches!(t.subject, Subject::A(_)) && face.types.contains(Types::CREATURE) {
        let mut opening = Opening::new(def, place, "destroy the source beside another creature");
        opening.permanent(P0, mine);
        opening.cast(def, P0, names::GET_LOST);
        opening.aim(P0, source_name(def, place));
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
    if !died && filter == Filter::Any {
        let mut opening = Opening::new(def, place, "sacrifice a land");
        opening.permanent(P0, names::STRIP_MINE);
        opening.admit(def, names::STRIP_MINE);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate(P0, names::STRIP_MINE, 1)));
        opening.aim(P0, names::STRIP_MINE);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
    if let Some(excluded) = excluded_subtype(filter) {
        filtered_departure(def, place, face, excluded, out);
    }
    let Filter::All(parts) = filter else { return };
    if !died
        || !parts.iter().any(|part| {
            matches!(
                part,
                Filter::Whose(Players::You | Players::YouAnd(Players::EachTeammate))
            )
        })
    {
        return;
    }
    let counter = parts.iter().find_map(|part| match part {
        Filter::WithCounter(kind) => Some(kind.unwrap_or(CounterKind::PlusOne)),
        Filter::Modified => Some(CounterKind::PlusOne),
        _ => None,
    });
    let Some(kind) = counter else { return };
    for spell in [names::GET_LOST, names::BOOMERANG] {
        let mut opening = Opening::new(def, place, "remove a creature with a counter on it");
        push_permanent(&mut opening, Permanent::new(mine).counters(kind, 1));
        opening.cast(def, P0, spell);
        opening.aim(P0, mine);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
    if parts.contains(&Filter::Modified) {
        // An Aura its controller owns modifies a creature that has no counter.
        let mut opening = Opening::new(def, place, "destroy a creature with an Aura on it");
        opening.permanent(P0, mine);
        opening.permanent(P0, names::ISLAND);
        opening.cast(def, P0, names::PSIONIC_GIFT);
        opening.aim(P0, mine);
        opening.cast(def, P0, names::GET_LOST);
        opening.aim(P0, mine);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Icy Manipulator taps a creature: one an opponent controls, then one of your own, only one of
/// which most subjects accept.
fn taps(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    for (owner, label) in [
        (P1, "tap a creature an opponent controls"),
        (P0, "tap a creature you control"),
    ] {
        let creature = props::FLIER.card;
        let mut opening = Opening::new(def, place, label);
        opening.permanent(owner, creature);
        opening.permanent(P0, names::ICY_MANIPULATOR);
        opening.admit(def, names::ICY_MANIPULATOR);
        opening.stimuli.push(Stimulus::Try(Action::activate(
            P0,
            names::ICY_MANIPULATOR,
            0,
        )));
        opening.aim(P0, creature);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// A matching creature attacks, or Icy Manipulator taps the only matching land. Tapping the
/// land to pay for a spell would trigger during the payment, which `XMage`'s scripts can't follow.
fn becomes_tapped(
    def: &'static CardDef,
    place: Place,
    t: &Trigger,
    filter: Filter,
    out: &mut Vec<Opening>,
) {
    let parts = match filter {
        Filter::All(parts) => parts,
        _ => &[filter],
    };
    if let Some(land) = land_type(parts) {
        let player = if parts.contains(&Filter::Whose(&Players::EachOpponent)) {
            P1
        } else {
            P0
        };
        let mut opening = Opening::new(def, place, "tap the only matching land");
        for setup in &mut opening.start.setup.players {
            let mut board = setup.permanents.to_vec();
            board.retain(|p| p.card != land);
            setup.permanents = Vec::leak(board);
        }
        opening.permanent(player, land);
        opening.permanent(P0, names::ICY_MANIPULATOR);
        opening.admit(def, names::ICY_MANIPULATOR);
        opening.stimuli.push(Stimulus::Try(Action::activate(
            P0,
            names::ICY_MANIPULATOR,
            0,
        )));
        opening.aim(P0, land);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
        return;
    }
    if !players(t.whose).contains(&P0) {
        return;
    }
    let Some(card) = cast_partner(def, P0, filter, Zone::Battlefield) else {
        return;
    };
    if !crate::CARDS
        .get(card)
        .is_some_and(|c| c.front().types.contains(Types::CREATURE))
    {
        return;
    }
    let mut opening = declare(def, place, "attack with another matching creature", &[card]);
    opening.permanent(P0, card);
    opening.admit(def, card);
    stop_at(&mut opening, TurnStep::DeclareAttackers);
    out.push(opening);
}
