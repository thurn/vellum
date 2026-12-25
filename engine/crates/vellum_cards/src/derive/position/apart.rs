//! Positions in which a script can name each object a choice offers.
//!
//! A script names a card, and an oracle finds the object by that name, so neither can say which
//! of two objects of one name it means: player 0's or player 1's, the tapped or the untapped
//! one, the creature or the token that copies it. A choice needs an object whose name no other
//! candidate shares, and the functions here add one where the usual position has none.

use vellum_card::{
    Ability, AbilityKind, CardDef, CastingOption, CostAction, CostPart, Effect, Filter, ManaColor,
    Seat, TargetKind, Zone,
};
use vellum_scenario::{P0, P1, Permanent, Scenario};

use super::Place;
use super::targets::{with_zones, zones};
use crate::derive::recipe::matches;
use crate::{CARDS, names, props};

/// Whether `filter` accepts the card named `card` as a permanent of `player`'s.
fn accepts(filter: Filter, card: &str, player: Seat) -> bool {
    CARDS
        .get(card)
        .is_some_and(|def| matches(filter, def, player, Zone::Battlefield))
}

/// Whether `ability` targets a permanent that may be `card` under `player`'s control, and
/// none that may be `not` under `other`'s.
fn targets_only(
    ability: &Ability,
    (card, player): (&str, Seat),
    (not, other): (&str, Seat),
) -> bool {
    ability.targets().iter().any(|t| {
        t.kind == TargetKind::Permanent
            && accepts(t.filter, card, player)
            && !accepts(t.filter, not, other)
    })
}

/// The permanents to add to player 0's side of a starting position, so that each choice of
/// `def`'s has a candidate with a name of its own.
pub(super) fn candidates(def: &'static CardDef, place: Place) -> Vec<Permanent> {
    match place {
        Place::Hand if copied_as_cast(def) => vec![Permanent::new(props::VANILLA.card)],
        Place::Battlefield(face) => (def.face(face).abilities.iter())
            .filter_map(basic_sacrificed_and_tapped)
            .map(|land| Permanent::new(land).tapped())
            .collect(),
        _ => Vec::new(),
    }
}

/// What [`names_apart`] may add to each player's side.
pub(in crate::derive) const APART: [(Seat, [&str; 2]); 2] = [
    (P0, [names::SNOW_COVERED_PLAINS, props::GREEN_CREATURE.card]),
    (
        P1,
        [names::SNOW_COVERED_ISLAND, props::GREEN_WHITE_CREATURE.card],
    ),
];

/// `start` with a land and a creature for each player that share their names with nothing else
/// there, untapped: the ones a script can name where a question takes a land or a creature and
/// each of the others has a double, as after a spell's mana has tapped one land of each type.
pub(in crate::derive) fn names_apart(def: &CardDef, start: &Scenario) -> Scenario {
    let (mut battlefield, graveyards) = zones(start);
    for (seat, added) in APART {
        for card in added {
            if card != def.name && !battlefield.iter().flatten().any(|p| p.card == card) {
                battlefield[seat.index()].push(Permanent::new(card));
            }
        }
    }
    with_zones(start, battlefield, graveyards)
}

/// Whether casting `def` makes a copy of it, a token by offspring or a copy of the spell, and
/// the card targets a permanent only player 0 can control. The position has no such permanent
/// but the lands, tapped and untapped of each name, and the two copies of the card.
fn copied_as_cast(def: &CardDef) -> bool {
    let offspring = (def.faces.iter().flat_map(|face| face.casting))
        .any(|option| matches!(option, CastingOption::Offspring(_)));
    let abilities = || def.faces.iter().flat_map(|face| face.abilities);
    let copies = || {
        abilities()
            .flat_map(crate::derive::instructions)
            .any(|(effect, _)| effect.any(&|e| matches!(e, Effect::CopySpell { .. })))
    };
    let own = |ability| {
        targets_only(
            ability,
            (props::VANILLA.card, P0),
            (props::VANILLA.card, P1),
        )
    };
    abilities().any(own) && (offspring || copies())
}

/// The snow-covered land of the one basic land type `ability` sacrifices a land of, where its
/// mana cost taps a land of that type first, as Mire Shade's "{B}, Sacrifice a Swamp" does: the
/// tapped Swamp and an untapped one then share a name.
fn basic_sacrificed_and_tapped(ability: &Ability) -> Option<&'static str> {
    if ability.kind() != AbilityKind::Activated {
        return None;
    }
    let filter = ability.cost().parts().iter().find_map(|part| match part {
        CostPart::Chosen(CostAction::Sacrifice, chosen) => Some(chosen.filter),
        _ => None,
    })?;
    let mut accepted = [
        (ManaColor::White, names::PLAINS, names::SNOW_COVERED_PLAINS),
        (ManaColor::Blue, names::ISLAND, names::SNOW_COVERED_ISLAND),
        (ManaColor::Black, names::SWAMP, names::SNOW_COVERED_SWAMP),
        (
            ManaColor::Red,
            names::MOUNTAIN,
            names::SNOW_COVERED_MOUNTAIN,
        ),
        (ManaColor::Green, names::FOREST, names::SNOW_COVERED_FOREST),
    ]
    .into_iter()
    .filter(|&(_, land, _)| accepts(filter, land, P0));
    let (color, _, snow) = accepted.next()?;
    (accepted.next().is_none() && ability.cost().mana.symbols[color.index()] > 0).then_some(snow)
}

/// `start` with another artifact in place of player 1's, where `ability` targets an artifact but
/// no creature, and player 0 has an artifact of the same name to sacrifice or untap.
pub(in crate::derive) fn opponents_artifact_apart(
    def: &CardDef,
    ability: &Ability,
    start: &Scenario,
) -> Scenario {
    let artifact = props::ARTIFACT.card;
    if def.name == names::MILLSTONE
        || !targets_only(ability, (artifact, P1), (props::FLIER.card, P1))
    {
        return *start;
    }
    let (mut battlefield, graveyards) = zones(start);
    for permanent in &mut battlefield[P1.index()] {
        if permanent.card == artifact {
            *permanent = Permanent::new(names::MILLSTONE);
        }
    }
    with_zones(start, battlefield, graveyards)
}

/// The permanents to add to player 0's side for a repeated trigger that copies the permanent it
/// targets: after the first copy, that permanent and its token share a name. There are two,
/// artifacts where the trigger takes them, since a creature may die in the combat between.
pub(in crate::derive) fn more_to_copy(ability: &Ability) -> &'static [&'static str] {
    const ARTIFACTS: &[&str] = &[names::MILLSTONE, props::EQUIPMENT.card];
    const CREATURES: &[&str] = &[props::VANILLA.card, props::COLORLESS_CREATURE.card];
    let copies = crate::derive::instructions(ability)
        .any(|(effect, _)| effect.any(&|e| matches!(e, Effect::CreateCopies { .. })));
    let own = |card| targets_only(ability, (card, P0), (card, P1));
    [ARTIFACTS, CREATURES]
        .into_iter()
        .find(|cards| copies && own(cards[0]))
        .unwrap_or_default()
}
