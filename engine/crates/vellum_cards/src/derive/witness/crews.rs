//! Last openings for a creature that crews with more than its power, or with its toughness
//! ([`Governed::CrewsWith`]), and for a card that creates such a token: a Vehicle that what it
//! counts as pays for exactly, and one that needs one more. Beside a creature that counts as more only
//! when it crews is also a Mount that it can't saddle. The generator plays these after every
//! other opening of the card, so the numbers of the scenarios before them stay the same.

use std::cell::Cell;

use vellum_card::{
    Ability, Amount, Behavior, CardDef, CounterKind, CrewPower, Face, Governed, Types,
};
use vellum_scenario::{Action, P0, Permanent};
use vellum_scenario_types::ME;

use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::derive::recipe::{Opening, make_token_beside};
use crate::names;

/// Vehicles whose first ability is crew, by the power it asks for.
const VEHICLES: [(u8, &str); 3] = [
    (3, names::IRONTREAD_CRUSHER),
    (4, names::ARADARA_EXPRESS),
    (6, names::CONSULATE_DREADNOUGHT),
];

/// A Mount with saddle 3, its only activated ability.
const MOUNT: (u8, &str) = (3, names::CAUSTIC_BRONCO);

pub(in crate::derive) fn openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for place in Place::of(def) {
        if let Place::Battlefield(ix) = place
            && def.face(ix).abilities.iter().any(|a| {
                matches!(
                    a.condition(),
                    Some(vellum_card::Condition::AttackedOrBlockedThisCombat(_))
                )
            })
            && let Some(index) = def.face(ix).abilities.iter().position(Ability::is_crew)
            && let Ok(index) = u8::try_from(index)
        {
            let mut opening =
                Opening::new(def, place, "crew and attack to trigger at end of combat");
            opening.start.setup.players[P0.index()].permanents = Vec::leak(vec![
                Permanent::new(def.name),
                Permanent::new(names::GRIZZLY_BEARS),
            ]);
            opening.admit(def, names::GRIZZLY_BEARS);
            opening.stimuli = vec![
                Stimulus::Try(Action::activate(P0, def.name, index)),
                Stimulus::PassUntil(
                    crate::derive::position::TURN,
                    vellum_engine::TurnStep::PostcombatMain,
                ),
                Stimulus::Keep,
            ];
            out.push(opening);
        }
        if let Place::Battlefield(ix) = place
            && let Some(counts_as) = crews_as(def.face(ix))
        {
            by_itself(def, place, counts_as, power_times(def.face(ix)), &mut out);
            if crews_better_than_it_saddles(def.face(ix)) {
                let mut opening = Opening::new(def, place, fails_to_saddle());
                opening.start.setup.players[P0.index()].permanents =
                    Vec::leak(vec![Permanent::new(def.name), Permanent::new(MOUNT.1)]);
                opening.start.interaction = &[];
                opening.admit(def, MOUNT.1);
                cant_activate(&mut opening, MOUNT.1);
                out.push(opening);
            }
        }
    }
    for &token in def.tokens {
        if let Some(counts_as) = crews_as(token.front())
            && let Some(made) = creates_a_fixed_number(def, token)
        {
            // Together, where it creates several.
            for (vehicle, pays) in around(counts_as.saturating_mul(made)) {
                let label = format!("create {} and {}", token.name, words(vehicle, pays));
                let label = if made == 1 {
                    label
                } else {
                    label.replace("with it alone", "with them alone")
                };
                let extra = [Permanent::new(vehicle)];
                if let Some(mut opening) = make_token_beside(def, token, label, &extra) {
                    opening.admit(def, vehicle);
                    crew(&mut opening, vehicle, pays);
                    out.push(opening);
                }
            }
            if made == 1 && crews_better_than_it_saddles(token.front()) {
                let label = format!("create {} and {}", token.name, fails_to_saddle());
                let extra = [Permanent::new(MOUNT.1)];
                if let Some(mut opening) = make_token_beside(def, token, label, &extra) {
                    opening.admit(def, MOUNT.1);
                    cant_activate(&mut opening, MOUNT.1);
                    out.push(opening);
                }
            }
        }
    }
    out
}

/// What a creature with this face alone counts as when it crews, if a rule of its own says so.
fn crews_as(face: &Face) -> Option<u8> {
    let (mut base, mut plus, mut says) = (face.power?, 0, false);
    let times = power_times(face);
    for ability in face.abilities {
        if let Some(Governed::CrewsWith { by, .. }) = ability.rule().map(|rule| rule.what) {
            says = true;
            match by {
                CrewPower::Plus(n) | CrewPower::PlusToCrew(n) => plus += n,
                CrewPower::Times(_) => {}
                CrewPower::Toughness | CrewPower::ToughnessToCrew => base = face.toughness?,
            }
        }
    }
    let total = u8::try_from(i64::from(base)).ok()?;
    let total = total.checked_mul(times)?.checked_add(plus)?;
    (says && face.types.contains(Types::CREATURE)).then_some(total)
}

/// How many times its power a creature with this face counts as having when it crews.
fn power_times(face: &Face) -> u8 {
    (face.abilities.iter())
        .filter_map(Ability::rule)
        .fold(1, |times: u8, rule| {
            if let Governed::CrewsWith {
                by: CrewPower::Times(n),
                ..
            } = rule.what
            {
                times.saturating_mul(n)
            } else {
                times
            }
        })
}

/// Whether a creature with this face alone could saddle [`MOUNT`] with what it counts as when it
/// crews, but not with its power, which is what it saddles with.
fn crews_better_than_it_saddles(face: &Face) -> bool {
    let crews_only = face.abilities.iter().any(|ability| {
        matches!(
            ability.rule().map(|rule| rule.what),
            Some(Governed::CrewsWith {
                by: CrewPower::PlusToCrew(_) | CrewPower::ToughnessToCrew | CrewPower::Times(_),
                ..
            })
        )
    });
    crews_only
        && face
            .power
            .is_some_and(|power| i64::from(power) < i64::from(MOUNT.0))
        && crews_as(face).is_some_and(|counts_as| counts_as >= MOUNT.0)
}

fn fails_to_saddle() -> String {
    format!("fail to saddle {} with it alone", MOUNT.1)
}

/// The Vehicle that `power` pays for exactly, and the next one, which it can't pay for.
fn around(power: u8) -> impl Iterator<Item = (&'static str, bool)> {
    let exact = (VEHICLES.iter()).filter(move |(n, _)| *n == power);
    let more = (VEHICLES.iter()).filter(move |(n, _)| *n == power + 1);
    (exact.map(|(_, name)| (*name, true))).chain(more.map(|(_, name)| (*name, false)))
}

/// The creature alone beside a Vehicle with crew 6: with enough +1/+1 counters to pay exactly,
/// and with one fewer. Each counter adds one to its power and one to its toughness, and `each` to
/// what it crews with.
fn by_itself(def: &'static CardDef, place: Place, counts_as: u8, each: u8, out: &mut Vec<Opening>) {
    let (crew_cost, vehicle) = VEHICLES[2];
    let Some(short) = crew_cost.checked_sub(counts_as) else {
        return;
    };
    let short = short.div_ceil(each);
    for (counters, pays) in [(Some(short), true), (short.checked_sub(1), false)] {
        let Some(counters) = counters else {
            continue;
        };
        let mut opening = Opening::new(def, place, words(vehicle, pays));
        opening.start.setup.players[P0.index()].permanents = Vec::leak(vec![
            Permanent::new(def.name).counters(CounterKind::PlusOne, counters),
            Permanent::new(vehicle),
        ]);
        opening.start.interaction = &[];
        opening.admit(def, vehicle);
        crew(&mut opening, vehicle, pays);
        out.push(opening);
    }
}

fn words(vehicle: &str, pays: bool) -> String {
    if pays {
        format!("crew {vehicle} with it alone")
    } else {
        format!("fail to crew {vehicle} with it alone")
    }
}

fn crew(opening: &mut Opening, vehicle: &'static str, pays: bool) {
    if pays {
        (opening.stimuli).push(Stimulus::Try(Action::activate(P0, vehicle, 0)));
    } else {
        cant_activate(opening, vehicle);
    }
}

fn cant_activate(opening: &mut Opening, permanent: &'static str) {
    opening.stimuli.extend([
        Stimulus::Act(ME.can_activate(permanent, false)),
        Stimulus::Keep,
    ]);
}

/// How many of `token` an ability of `def` creates, where the number is printed, so that playing
/// it makes them without anything else.
fn creates_a_fixed_number(def: &CardDef, token: &CardDef) -> Option<u8> {
    let creates = |ability: &Ability| {
        let made = Cell::new(None);
        if let Behavior::Data(effect) = ability.body() {
            effect.any(&|e| {
                if let Some((_, Amount::Fixed(n @ 1..))) = e.creates_named_token(token.name) {
                    made.set(Some(n));
                }
                made.get().is_some()
            });
        }
        made.get()
    };
    (def.faces.iter()).find_map(|face| face.abilities.iter().find_map(creates))
}
