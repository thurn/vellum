//! Last openings for a creature that crews with more than its power, or with its toughness
//! ([`Governed::CrewsWith`]), and for a card that creates such a token: a Vehicle that what it
//! counts as pays for exactly, and one that needs one more. The generator plays these after every
//! other opening of the card, so the numbers of the scenarios before them stay the same.

use vellum_card::{
    Ability, Amount, Behavior, CardDef, CounterKind, CrewPower, Effect, Face, Governed, Types,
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

pub(in crate::derive) fn openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for place in Place::of(def) {
        if let Place::Battlefield(ix) = place
            && let Some(counts_as) = crews_as(def.face(ix))
        {
            by_itself(def, place, counts_as, &mut out);
        }
    }
    for &token in def.tokens {
        if let Some(counts_as) = crews_as(token.front())
            && creates_a_fixed_number(def, token)
        {
            for (vehicle, pays) in around(counts_as) {
                let label = format!("create {} and {}", token.name, words(vehicle, pays));
                let extra = [Permanent::new(vehicle)];
                if let Some(mut opening) = make_token_beside(def, token, label, &extra) {
                    opening.admit(def, vehicle);
                    crew(&mut opening, vehicle, pays);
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
    for ability in face.abilities {
        if let Some(Governed::CrewsWith { by, .. }) = ability.rule().map(|rule| rule.what) {
            says = true;
            match by {
                CrewPower::Plus(n) => plus += n,
                CrewPower::Toughness => base = face.toughness?,
            }
        }
    }
    let total = u8::try_from(i64::from(base)).ok()?.checked_add(plus)?;
    (says && face.types.contains(Types::CREATURE)).then_some(total)
}

/// The Vehicle that `power` pays for exactly, and the next one, which it can't pay for.
fn around(power: u8) -> impl Iterator<Item = (&'static str, bool)> {
    let exact = (VEHICLES.iter()).filter(move |(n, _)| *n == power);
    let more = (VEHICLES.iter()).filter(move |(n, _)| *n == power + 1);
    (exact.map(|(_, name)| (*name, true))).chain(more.map(|(_, name)| (*name, false)))
}

/// The creature alone beside a Vehicle with crew 6: with enough +1/+1 counters to pay exactly,
/// and with one fewer. Each counter adds one to its power and one to its toughness.
fn by_itself(def: &'static CardDef, place: Place, counts_as: u8, out: &mut Vec<Opening>) {
    let (crew_cost, vehicle) = VEHICLES[2];
    let Some(short) = crew_cost.checked_sub(counts_as) else {
        return;
    };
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
        opening.stimuli.extend([
            Stimulus::Act(ME.can_activate(vehicle, false)),
            Stimulus::Keep,
        ]);
    }
}

/// Whether an ability of `def` creates `token` a printed number of times, so that playing it
/// makes one without anything else.
fn creates_a_fixed_number(def: &CardDef, token: &CardDef) -> bool {
    let creates = |ability: &Ability| {
        matches!(ability.body(), Behavior::Data(effect) if effect.any(&|e| matches!(
            e,
            Effect::CreateTokens { token: made, count: Amount::Fixed(1..), .. }
                if made.name == token.name
        )))
    };
    (def.faces.iter()).any(|face| face.abilities.iter().any(creates))
}
