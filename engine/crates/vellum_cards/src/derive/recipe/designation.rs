//! Reaching designations before generating the actions they enable.

use vellum_card::definition::Shape;
use vellum_card::{
    Ability, Amount, CardDef, Castings, Comparison, Condition, Designation, FaceIx, Rewrite,
};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent};

use super::opening::{Opening, open_recipe, source_name};
use super::{Recipe, trigger};
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN, preamble, with_filter_partners};
use crate::derive::witness::followed;
use crate::names;

/// The activations that take a Class from its initial level to `level`. The runner
/// resolves each activation and any triggers it creates before taking the next one.
fn level_bars(def: &'static CardDef, place: Place, level: u8) -> Option<Vec<Stimulus>> {
    let Place::Battlefield(face) = place else {
        return None;
    };
    let abilities = def.face(face).abilities;
    let source = source_name(def, place);
    (2..=level)
        .map(|level| {
            let index = abilities
                .iter()
                .position(|a| a.designation() == Designation::LevelUp(level))?;
            Some(Stimulus::Try(Action::activate(
                P0,
                source,
                u8::try_from(index).ok()?,
            )))
        })
        .collect()
}

/// Gain a level to exercise its bar and any abilities that trigger on that change.
pub(super) fn reach_level(def: &'static CardDef, place: Place, level: u8) -> Option<Opening> {
    let mut opening = Opening::new(def, place, format!("reach Class level {level}"));
    opening.stimuli.extend(level_bars(def, place, level)?);
    Some(opening)
}

pub(super) fn openings(def: &'static CardDef, place: Place) -> Vec<Opening> {
    if place == Place::Hand {
        return cast_prepare_spell(def, place)
            .into_iter()
            .chain(special_action_then_cast(def, place))
            .chain(cast_strive_free(def, place))
            .collect();
    }
    let Place::Battlefield(face) = place else {
        return Vec::new();
    };
    let mut openings = Vec::new();
    for ability in def.face(face).abilities {
        let (Designation::AtLevel(level), Some(event)) = (ability.designation(), ability.trigger())
        else {
            continue;
        };
        for recipe in trigger(*event) {
            if matches!(recipe, Recipe::ClassLevel(_)) {
                continue;
            }
            let (Some(mut opening), Some(bars)) = (
                open_recipe(def, place, recipe),
                level_bars(def, place, level),
            ) else {
                continue;
            };
            let beginning = preamble(def, place).len();
            opening.stimuli.splice(beginning..beginning, bars);
            opening.label = format!("{} at Class level {level}", opening.label);
            if let Some(mut with_targets) = with_filter_partners(def, place, &opening.start) {
                let mut interaction =
                    [opening.start.interaction, with_targets.interaction].concat();
                interaction.sort_unstable();
                interaction.dedup();
                with_targets.interaction = Vec::leak(interaction);
                opening.start = with_targets;
            }
            openings.push(opening);
        }
    }
    if let Some(solve) = solve_with_empty_hand(def, place, def.face(face).abilities) {
        openings.push(solve);
    }
    openings
}

/// Cast a strive spell from its owner's hand for free with Omniscience. Strive's increase is
/// an additional cost, which a cast without paying the mana cost still pays (see CR 118.9d),
/// so the targets beyond the first are limited by the mana left, where a free cast that
/// dropped the increase would take any number.
fn cast_strive_free(def: &'static CardDef, place: Place) -> Option<Opening> {
    let strive = |a: &Ability| a.designation() == Designation::Strive;
    if !def.front().abilities.iter().any(strive) {
        return None;
    }
    let mut opening = Opening::new(def, place, "cast it for free with Omniscience");
    opening.permanent(P0, names::OMNISCIENCE);
    opening.admit(def, names::OMNISCIENCE);
    opening.stimuli.push(Stimulus::Try(Action::Cast {
        player: P0,
        card: def.name,
        face: FaceIx::FRONT,
        costs: Castings::FREE,
    }));
    Some(opening)
}

/// The inset can be cast after the creature resolves and its entry replacement prepares it.
fn cast_prepare_spell(def: &'static CardDef, place: Place) -> Option<Opening> {
    if def.shape != Shape::Prepared
        || !def.front().abilities.iter().any(|ability| {
            ability
                .replacement()
                .is_some_and(|replacement| replacement.rewrite == Rewrite::EntersPrepared)
        })
    {
        return None;
    }
    let mut opening = Opening::new(def, place, "cast the prepare spell");
    opening.stimuli.extend([
        Stimulus::CastFrom(P0, def.face_name(FaceIx::FRONT), Zone::Hand),
        Stimulus::CastFrom(P0, def.face_name(FaceIx::BACK), Zone::Exile),
    ]);
    Some(opening)
}

/// Start early enough to solve the Case and reach its controller's next upkeep.
/// The same empty-hand condition is used for any Case that checks hand size.
fn solve_with_empty_hand(
    def: &'static CardDef,
    place: Place,
    abilities: &[Ability],
) -> Option<Opening> {
    let empty_hand = vellum_card::prelude::hand_of(&vellum_card::Players::You);
    if !abilities.iter().any(|a| {
        a.designation() == Designation::ToSolve
            && matches!(
                a.condition(),
                Some(Condition::Compare(Amount::Count(cards), Comparison::Equal, Amount::Fixed(0)))
                    if **cards == empty_hand
            )
    }) {
        return None;
    }
    let mut opening = Opening::new(def, place, "solve with an empty hand and reach upkeep");
    opening.start = opening
        .start
        .at(TURN - 2, P0, TurnStep::PrecombatMain)
        .hand(P0, &[]);
    opening.stimuli = vec![
        Stimulus::PassUntil(TURN - 2, TurnStep::End),
        Stimulus::PassUntil(TURN, TurnStep::Upkeep),
    ];
    Some(opening)
}

/// Plot or foretell the card from its owner's hand in their main phase, then cast it from
/// exile in their main phase two turns later, plotted or foretold: the starting positions of a
/// plotted and a foretold card in exile (see CR 702.170d and CR 702.143a). A suspended card
/// is not cast from exile at priority: each of its owner's upkeeps removes a time counter, and
/// the last one's trigger offers the cast without paying its mana cost (see CR 702.62a), which
/// the play answers as it comes. Keeping only the lands that pay the suspend cost leaves the
/// player unable to pay the card's full mana cost if a mutant drops `free: true`.
fn special_action_then_cast(def: &'static CardDef, place: Place) -> Option<Opening> {
    let abilities = def.front().abilities;
    // A card discarded as a special action is never cast later.
    let index = abilities
        .iter()
        .position(|a| a.is_special_action() && !a.is_discard_as_special_action())?;
    let mut opening = Opening::new(def, place, "take its special action, then cast it later");
    if let Some(time) = followed::time_counters(&abilities[index]) {
        let start_turn = TURN;
        let end_turn = start_turn + 2 * u16::from(time);
        opening.start = opening.start.at(start_turn, P0, TurnStep::PrecombatMain);
        let cost = followed::suspend_mana(&abilities[index]);
        let lands = [
            names::PLAINS,
            names::ISLAND,
            names::SWAMP,
            names::MOUNTAIN,
            names::FOREST,
            names::WASTES,
        ];
        let mut permanents: Vec<Permanent> = opening.start.setup.players[P0.index()]
            .permanents
            .iter()
            .copied()
            .filter(|permanent| {
                crate::CARDS.get(permanent.card).is_none_or(|card| {
                    !card
                        .face(permanent.face)
                        .abilities
                        .iter()
                        .any(|a| a.kind() == vellum_card::AbilityKind::Mana)
                })
            })
            .collect();
        for (land, symbols) in lands.into_iter().zip(cost.symbols) {
            for _ in 0..symbols {
                permanents.push(Permanent::new(land));
            }
        }
        for _ in 0..cost.generic {
            permanents.push(Permanent::new(names::ISLAND));
        }
        opening.start.setup.players[P0.index()].permanents = Vec::leak(permanents);
        let draw_depth = usize::from(time) + 3;
        for seat in [P0, P1] {
            let lib = &mut opening.start.setup.players[seat.index()].library;
            if lib.len() < draw_depth {
                let mut padded = lib.to_vec();
                padded.resize(draw_depth, names::ISLAND);
                *lib = Vec::leak(padded);
            }
        }
        opening.stimuli.clear();
        let ability = &abilities[index];
        followed::take_suspend(&mut opening, def, u8::try_from(index).ok()?, ability);
        (opening.stimuli).push(Stimulus::PassUntil(end_turn, TurnStep::PrecombatMain));
        return Some(opening);
    }
    opening.start = opening.start.at(TURN - 2, P0, TurnStep::PrecombatMain);
    opening.stimuli = vec![
        Stimulus::Try(Action::activate(P0, def.name, u8::try_from(index).ok()?)),
        Stimulus::PassUntil(TURN, TurnStep::PrecombatMain),
        Stimulus::CastFrom(P0, def.name, Zone::Exile),
    ];
    Some(opening)
}
