//! Plays that need a particular event before the trigger, such as attaching its
//! source, casting spells on the preceding turn or approaching a threshold.

use vellum_card::{
    Ability, Amount, CardDef, Comparison, Condition, CounterKind, Draws, Face, Filter, Objects,
    Players, Seat, Span, Stat, Subject, Subtype, Tally, TargetKind, Trigger, TriggerEvent,
    TurnStep, Types, Zone,
};
use vellum_scenario::{Action, P0, P1, Permanent};
use vellum_scenario_types::ME;

use super::{add_mana_for, attached, attack_lower_life, events::cycle_cards, has_subtype};
use crate::derive::play::{Stimulus, step_stops};
use crate::derive::position::{LAST_TURN, Place, TURN};
use crate::derive::recipe::{self, Opening, players};
use crate::{names, props};

pub(super) fn append(def: &'static CardDef, out: &mut Vec<Opening>) {
    suspend(def, out);
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        if has_subtype(face, Subtype::Aura) || has_subtype(face, Subtype::Equipment) {
            for ability in face.abilities.iter().chain(face.grants) {
                if let Some(t) = ability.trigger()
                    && !t.delayed
                    && let TriggerEvent::Step(step) = t.event
                {
                    for stop in step_stops(step) {
                        if let Some(mut opening) =
                            attached(def, place, face, "reach a step while attached")
                        {
                            opening.stimuli.extend([stop, Stimulus::Keep]);
                            out.push(opening);
                        }
                    }
                }
            }
        }
        for ability in face.abilities {
            let Some(t) = ability.trigger() else { continue };
            if t.delayed || !ability.zones().contains(Zone::Battlefield) {
                continue;
            }
            conditions(def, place, ability, t.event, out);
            match t.event {
                TriggerEvent::Cycles => {
                    for &player in players(t.whose) {
                        if let Some(mut discard) = recipe::discard(def, place, player) {
                            discard.stimuli.push(Stimulus::Keep);
                            out.push(discard);
                        }
                        let mut cycle = Opening::new(def, place, "cycle a different card");
                        cycle.own_turn(player);
                        cycle_cards(def, &mut cycle, player, 1);
                        cycle.stimuli.push(Stimulus::Keep);
                        out.push(cycle);
                    }
                }
                TriggerEvent::Draws(Draws::Nth(n @ 2..=3)) => {
                    for &player in players(t.whose) {
                        out.push(repeated_draws(def, place, player, n));
                    }
                }
                _ => subjects(def, place, face, ability, t, out),
            }
        }
    }
}

/// Start before the first draw step so each turn needs the same number of extra
/// draws. Two turns of up to three draws fit the ordinary six-card library.
fn repeated_draws(def: &'static CardDef, place: Place, player: Seat, n: u8) -> Opening {
    let mut opening = Opening::new(def, place, format!("draw {n} cards on each of two turns"));
    let first = if player == P0 { TURN } else { LAST_TURN };
    opening.start = opening.start.at(TURN - 1, P1, TurnStep::PostcombatMain);
    opening.start.setup.players[player.index()].hand = &[];
    opening.stimuli.clear();
    for turn in [first, first + 2] {
        opening
            .stimuli
            .push(Stimulus::PassUntil(turn, TurnStep::PrecombatMain));
        cycle_cards(def, &mut opening, player, n - 1);
    }
    opening.stimuli.push(Stimulus::Keep);
    opening
}

/// Suspension is a hand action. A bare card in exile has no time counters.
/// Wait through the last upkeep to distinguish one remaining counter from two.
fn suspend(def: &'static CardDef, out: &mut Vec<Opening>) {
    for (index, a) in def.front().abilities.iter().enumerate() {
        let Some(time) = a.suspend_time() else {
            continue;
        };
        let mut bare = Opening::new(def, Place::Exile, "reach upkeep with no time counters");
        bare.stimuli.extend([
            Stimulus::PassUntil(TURN + 2, TurnStep::Upkeep),
            Stimulus::Keep,
        ]);
        out.push(bare);
        for n in (1..=time).filter(|&n| n == 1 || n == time) {
            let mut opening = Opening::new(
                def,
                Place::Hand,
                format!("reach upkeep {n} while suspended"),
            );
            opening.stimuli.extend([
                Stimulus::Try(Action::activate(
                    P0,
                    def.name,
                    u8::try_from(index).expect("ability index"),
                )),
                Stimulus::PassUntil(TURN + 2 * u16::from(n), TurnStep::Upkeep),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }
    }
}

fn growth(def: &'static CardDef, place: Place, ability: &Ability, out: &mut Vec<Opening>) {
    if ability.is_evolve() {
        // A 0/2 can exceed only toughness. A 3/1 can exceed only power
        // when the source is a 1/1.
        for (card, counters) in [
            (props::COLORLESS_CREATURE.card, 0),
            (props::FLIER.card, 0),
            (names::WALL_OF_RUNES, 0),
            (props::VANILLA.card, 2),
        ] {
            let mut opening = Opening::new(def, place, "vary power and toughness independently");
            // Some sources start with counters to pay for an activation. Choose
            // their size here so the entering creature can also fail both tests.
            let mine = &mut opening.start.setup.players[P0.index()];
            let mut permanents = mine.permanents.to_vec();
            if let Some(source) = permanents.iter_mut().find(|p| p.card == def.name) {
                source.counters = None;
                if counters > 0 {
                    *source = source.counters(CounterKind::PlusOne, counters);
                }
            }
            mine.permanents = Vec::leak(permanents);
            // A counter cost can become payable as the creature grows. Show the
            // offer after combat so the client keeps the distinct precombat stop
            // on the turn after an activation.
            if def
                .front()
                .abilities
                .iter()
                .any(|a| a.cost().removes().is_some())
            {
                opening.start = opening.start.at(TURN, P0, TurnStep::PostcombatMain);
                opening.stimuli.clear();
            }
            opening.cast(def, P0, card);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
    if ability.renown_count().is_some() {
        let mut opening = Opening::new(def, place, "attack again after becoming renowned");
        // Specify the first attack. Otherwise both combats offer the same choices
        // and the generator explores the choice to attack only once.
        opening.start = opening.start.at(TURN, P0, TurnStep::BeginningOfCombat);
        opening.start.setup.players[P1.index()].permanents = &[];
        for player in &mut opening.start.setup.players {
            player.hand = &[];
        }
        opening.stimuli = vec![
            Stimulus::Act(ME.attacks_with(recipe::source_name(def, place))),
            Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
            Stimulus::PassUntil(TURN + 2, TurnStep::EndOfCombat),
            Stimulus::Keep,
        ];
        out.push(opening);
    }
}

fn conditions(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
    event: TriggerEvent,
    out: &mut Vec<Opening>,
) {
    growth(def, place, ability, out);
    let Some(Condition::Compare(left, _, Amount::Fixed(n))) = ability.condition() else {
        return;
    };
    match left {
        Amount::Tally(_, Tally::SpellsCast, Span::LastTurn)
        | Amount::Most(_, Amount::Tally(_, Tally::SpellsCast, Span::LastTurn))
            if event == TriggerEvent::Step(TurnStep::Upkeep) =>
        {
            previous_turn(def, place, out);
        }
        Amount::Count(Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: Players::You,
            filter: Filter::Types(Types::CREATURE),
        }) => {
            for count in [n.saturating_sub(1), *n] {
                let mut opening = Opening::new(
                    def,
                    place,
                    format!("check for {count} creature cards in the graveyard"),
                );
                opening.start.setup.players[P0.index()].graveyard =
                    Vec::leak(vec![props::VANILLA.card; usize::from(count)]);
                match event {
                    TriggerEvent::Attacks => attack_lower_life(&mut opening),
                    TriggerEvent::Step(step) => {
                        opening.permanent(P0, props::GREEN_CREATURE.card);
                        opening.stimuli = vec![Stimulus::PassUntil(TURN, step), Stimulus::Keep];
                    }
                    _ => continue,
                }
                out.push(opening);
            }
        }
        Amount::Count(Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(parts),
        }) if event == TriggerEvent::Enters => {
            let mut opening = Opening::new(def, Place::Hand, "enter beside a qualifying creature");
            let partner = if parts.contains(&Filter::WithCounter(Some(CounterKind::PlusOne))) {
                Permanent::new(props::GREEN_CREATURE.card).counters(CounterKind::PlusOne, 1)
            } else if power_filter(parts) {
                opening.admit(def, names::CRAW_WURM);
                Permanent::new(names::CRAW_WURM)
            } else {
                return;
            };
            let mine = &mut opening.start.setup.players[P0.index()];
            mine.permanents = Vec::leak([mine.permanents, &[partner]].concat());
            opening.cast(def, P0, def.name);
            opening.stimuli.extend([
                Stimulus::Try(Action::PlayLand {
                    player: P0,
                    card: names::PLAINS,
                }),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }
        _ => {}
    }
}

fn power_filter(parts: &[Filter]) -> bool {
    parts.iter().any(|p| {
        matches!(
            p,
            Filter::Stat {
                stat: Stat::Power,
                cmp: Comparison::AtLeast,
                ..
            }
        )
    })
}

/// Start after upkeep so the source keeps its initial face through the spells.
/// One spell and two spells straddle the threshold for a single player's count.
fn previous_turn(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    for (player, turn) in [(P0, TURN), (P1, TURN - 1)] {
        for count in 1..=2 {
            let mut opening = Opening::new(
                def,
                place,
                format!("reach upkeep after {count} spell casts by {player:?}"),
            );
            opening.start = opening.start.at(turn, player, TurnStep::PrecombatMain);
            let card = props::COLORLESS_CREATURE.card;
            opening.start.setup.players[player.index()].hand = Vec::leak(vec![card; count]);
            opening.stimuli = vec![Stimulus::Try(Action::cast(player, card)); count];
            opening.stimuli.extend([
                Stimulus::PassUntil(turn + 1, TurnStep::Upkeep),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }
    }
}

fn subjects(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    ability: &Ability,
    t: &Trigger,
    out: &mut Vec<Opening>,
) {
    match (t.event, t.subject) {
        (TriggerEvent::Enters, Subject::This)
            if ability
                .targets()
                .iter()
                .any(|target| target.kind == TargetKind::Spell) =>
        {
            // A land play leaves no spell for the extra trigger to target.
            let mut opening = Opening::new(def, place, "resolve another creature above a spell");
            opening.hand(P0, props::FLASH_CREATURE.card);
            opening.cast(def, P0, props::VANILLA.card);
            opening.stimuli.extend([
                Stimulus::Respond(Action::cast(P0, props::FLASH_CREATURE.card)),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }
        (TriggerEvent::CountersPut(kind), subject) => {
            let spell = match kind {
                Some(CounterKind::MinusOne) => names::SCAR,
                Some(CounterKind::PlusOne) if matches!(subject, Subject::This) => {
                    names::BATTLEGROWTH
                }
                _ => return,
            };
            let mut opening = Opening::new(def, place, "put a counter on a different creature");
            opening.permanent(P0, props::GREEN_CREATURE.card);
            opening.permanent(P0, names::FOREST);
            opening.cast(def, P0, spell);
            opening.aim(P0, props::GREEN_CREATURE.card);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
        (TriggerEvent::Casts, Subject::A(filter)) => {
            for &player in players(t.whose) {
                let cards = match filter {
                    Filter::AnyOf(parts) => parts
                        .iter()
                        .filter_map(|&part| recipe::cast_partner(def, player, part, Zone::Stack))
                        .collect(),
                    Filter::Multicolored => vec![props::VANILLA.card],
                    _ => return,
                };
                for card in cards {
                    let mut opening =
                        Opening::new(def, place, "test the spell filter with a single cast");
                    opening.own_turn(player);
                    add_mana_for(&mut opening, player, card, 1);
                    opening.cast(def, player, card);
                    opening.stimuli.push(Stimulus::Keep);
                    out.push(opening);
                }
            }
        }
        (TriggerEvent::Enters, Subject::A(Filter::All(parts))) if power_filter(parts) => {
            let mut opening = Opening::new(def, place, "cast a large nonartifact creature");
            add_mana_for(&mut opening, P0, names::CRAW_WURM, 1);
            opening.cast(def, P0, names::CRAW_WURM);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
        (TriggerEvent::Enters, Subject::A(filter)) => {
            let Some(land) = land_of_subtype(def, filter) else {
                return;
            };
            let mut opening = Opening::new(def, place, "play a matching land before combat");
            opening.hand(P0, land);
            opening.admit(def, land);
            opening.stimuli.extend([
                Stimulus::Try(Action::PlayLand {
                    player: P0,
                    card: land,
                }),
                Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }
        _ => damage(def, place, face, t, out),
    }
}

/// The basic lands tried by the ordinary land play cannot meet every subtype
/// filter. Find a land with the right printed characteristics for combat.
fn land_of_subtype(def: &CardDef, filter: Filter) -> Option<&'static str> {
    let is_land_type = |part: &Filter| {
        matches!(part, Filter::SubtypeWord(word)
        if word.read(&vellum_card::words::Words::NONE).card_type() == Types::LAND)
    };
    if !is_land_type(&filter)
        && !matches!(filter, Filter::All(parts) if parts.iter().any(is_land_type))
    {
        return None;
    }
    crate::CARDS
        .cards()
        .iter()
        .find(|card| card.name != def.name && recipe::matches_land(card, filter))
        .map(|card| card.name)
}

fn damage(def: &'static CardDef, place: Place, face: &Face, t: &Trigger, out: &mut Vec<Opening>) {
    match (t.event, t.subject) {
        (TriggerEvent::DealsDamage { .. }, Subject::A(Filter::All(parts)))
            if parts.contains(&Filter::Types(Types::ARTIFACT)) =>
        {
            for attacker in [props::VANILLA.card, names::BOULDERBORN_DRAGON] {
                let mut opening =
                    Opening::new(def, place, "attack with and without an artifact creature");
                opening.permanent(P0, attacker);
                opening.admit(def, attacker);
                opening.start.setup.players[P1.index()].permanents = &[];
                opening.stimuli.extend([
                    Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
                    Stimulus::Keep,
                ]);
                out.push(opening);
            }
        }
        (TriggerEvent::IsDealtDamage { .. }, Subject::A(filter))
            if face.types.contains(Types::CREATURE) =>
        {
            if let Some(card) = recipe::cast_partner(def, P0, filter, Zone::Battlefield) {
                let mut opening = Opening::new(def, place, "deal damage to a matching permanent");
                opening.permanent(P0, card);
                opening.admit(def, card);
                opening.cast(def, P0, names::LIGHTNING_BOLT);
                opening.aim(P0, card);
                opening.stimuli.push(Stimulus::Keep);
                out.push(opening);
            }
        }
        _ => {}
    }
}
