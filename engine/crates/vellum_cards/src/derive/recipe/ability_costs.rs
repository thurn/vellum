//! Openings that pay printed and reduced activation costs.

use vellum_card::words::Words;
use vellum_card::{
    AbilityKind, CardDef, CostAction, CounterKind, ManaCost, Measure, Subtype, Timing, Zone,
};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, P0, Permanent};
use vellum_scenario_types::ME;

use super::Opening;
use super::opening::{lands_for_mana_spent, source_name};
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::{names, props};

mod contrasts;
mod counted;
mod last_contrasts;
mod late_contrasts;
mod targeted;
mod whole;

pub(in crate::derive) use counted::counted_counter_openings;
pub(in crate::derive) use last_contrasts::last_activation_cost_openings;
pub(in crate::derive) use whole::whole_cost_openings;

/// Mana sources that pay `price` with one colorless mana left over, where omitting any
/// colorless source leaves the player at least one mana short (no choice of payment plan).
pub(in crate::derive::recipe) fn spare_sources(price: ManaCost) -> Option<Vec<Permanent>> {
    if price.generic == 0 {
        return None;
    }
    let colored = ManaCost {
        generic: 0,
        x: 0,
        ..price
    };
    let mut sources = lands_for_mana_spent(colored, ManaCost::NONE)?;
    let mut needed = u16::from(price.generic) + 1;
    if needed % 2 == 1 {
        sources.push(Permanent::new(names::GRIM_MONOLITH));
        needed -= 3;
    }
    sources.extend(std::iter::repeat_n(
        Permanent::new(names::CITY_OF_TRAITORS),
        usize::from(needed / 2),
    ));
    Some(sources)
}

/// Admit any non-shared mana sources added by [`spare_sources`].
pub(in crate::derive::recipe) fn admit_spare(
    out: &mut Opening,
    def: &CardDef,
    sources: &[Permanent],
) {
    for card in [names::GRIM_MONOLITH, names::CITY_OF_TRAITORS] {
        if sources.iter().any(|p| p.card == card) {
            out.admit(def, card);
        }
    }
}

/// Player 0 activates Jayemdae Tome's "{4}, {T}: Draw a card", whose generic mana the
/// reduction takes off. With `attach`, they first cast the card from hand on the Tome, as
/// an Aura that names "enchanted artifact". Four Islands pay for the reduced ability, and
/// for the Aura's {U}{U} before it.
pub(super) fn activate_reduced(def: &'static CardDef, place: Place, attach: bool) -> Opening {
    const TOME: &str = names::JAYEMDAE_TOME;
    let place = if attach { Place::Hand } else { place };
    let mut out = Opening::new(def, place, "activate an artifact's ability for less");
    out.permanent(P0, TOME);
    out.admit(def, TOME);
    for _ in 0..4 {
        out.permanent(P0, names::ISLAND);
    }
    if attach {
        out.cast(def, P0, def.name);
        out.aim(P0, TOME);
    }
    out.stimuli
        .push(Stimulus::Try(Action::activate(P0, TOME, 0)));
    out
}

/// Use the zone the ability works in, including the graveyard for embalm and eternalize.
/// The ordinary battlefield often has enough lands for both the printed and a higher cost.
pub(in crate::derive) fn activation_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut openings = Vec::new();
    for place in Place::of(def) {
        let (face, zone) = match place {
            Place::Hand => (def.front(), Zone::Hand),
            Place::Graveyard => (def.front(), Zone::Graveyard),
            Place::Exile => (def.front(), Zone::Exile),
            Place::Battlefield(f) => (def.face(f), Zone::Battlefield),
            Place::Mana(..) => continue,
        };
        for (index, ability) in face.abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated || !ability.zones().contains(zone) {
                continue;
            }
            let price = ability.cost().mana;
            let power = match ability.cost().measure() {
                Some(Measure::TotalPower(n)) if n > 0 => Some(n),
                _ => None,
            };
            if price.x != 0 || (price.is_zero() && power.is_none()) {
                continue;
            }
            let Some(mut resources) = lands_for_mana_spent(price, ManaCost::NONE) else {
                continue;
            };
            // One creature whose power exactly pays for crew or saddle
            // leaves no choice of which creature an oracle should tap.
            if let Some(power) = power {
                resources.push(
                    Permanent::new(props::COLORLESS_CREATURE.card)
                        .counters(CounterKind::PlusOne, power),
                );
            }
            let index = u8::try_from(index).expect("a face has fewer than 256 abilities");
            let activate = Stimulus::Try(Action::activate(P0, source_name(def, place), index));
            let mut exact = Opening::new(def, place, format!("pay exactly for ability {index}"));
            exact.fund(def, &resources);
            exact.stimuli.push(activate);
            // After embalm or eternalize resolves, the copy prevents the
            // snapshot from counting tapped lands. Observe payment first.
            if ability.graveyard_copy(face).is_some() {
                exact.stimuli.push(Stimulus::Hold);
            }
            openings.push(exact);

            // Leave the Vehicle without creatures so the alternate payment is forced.
            if let Some((_, other)) = ability.cost().crew_alternative()
                && matches!(
                    other.parts(),
                    [vellum_card::CostPart::Chosen(
                        CostAction::RemoveCounter(Some(CounterKind::Loyalty)),
                        _
                    )]
                )
            {
                let mut alt = Opening::new(def, place, format!("pay loyalty for ability {index}"));
                alt.permanent(P0, props::PLANESWALKER.card);
                alt.stimuli.push(activate);
                openings.push(alt);
            }

            // A copy can hide the number of lands tapped. Leave a single
            // mana in the pool instead. All the colored sources are needed,
            // and omitting even the smallest colorless source leaves the
            // player at least one short. Neither oracle has to choose a plan.
            if price.generic > 0 && power.is_none() && def.name != names::LEONIN_SCIMITAR {
                let Some(sources) = spare_sources(price) else {
                    continue;
                };
                let mut spare =
                    Opening::new(def, place, format!("spend one mana after ability {index}"));
                spare.fund(def, &sources);
                admit_spare(&mut spare, def, &sources);
                spare.stimuli.push(activate);
                spare.cast(def, P0, names::LEONIN_SCIMITAR);
                spare.stimuli.push(Stimulus::Quiet);
                openings.push(spare);
            }
        }
    }
    // Append new openings after existing ones so existing scenario numbers stay stable.
    append_extra_activation_openings(def, &mut openings);
    openings
}

/// Additional activation-cost witnesses: zero-mana and X-cost abilities, tapped-source
/// checks for `{T}` abilities (including `{T}, Sacrifice` where sacrifice hides the tap),
/// and Aura-attached own and granted activated abilities.
fn append_extra_activation_openings(def: &'static CardDef, openings: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let (face, zone) = match place {
            Place::Hand => (def.front(), Zone::Hand),
            Place::Graveyard => (def.front(), Zone::Graveyard),
            Place::Exile => (def.front(), Zone::Exile),
            Place::Battlefield(f) => (def.face(f), Zone::Battlefield),
            Place::Mana(..) => continue,
        };
        let all_battlefield_tap = matches!(place, Place::Battlefield(_))
            && face
                .abilities
                .iter()
                .filter(|a| {
                    a.kind() == AbilityKind::Activated && a.zones().contains(Zone::Battlefield)
                })
                .all(|a| a.cost().does(CostAction::Tap));
        for (index, ability) in face.abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated || !ability.zones().contains(zone) {
                continue;
            }
            let price = ability.cost().mana;
            let power = match ability.cost().measure() {
                Some(Measure::TotalPower(n)) if n > 0 => Some(n),
                _ => None,
            };
            let fixed = ManaCost { x: 0, ..price };
            let Some(mut resources) = lands_for_mana_spent(fixed, ManaCost::NONE) else {
                continue;
            };
            if let Some(power) = power {
                resources.push(
                    Permanent::new(props::COLORLESS_CREATURE.card)
                        .counters(CounterKind::PlusOne, power),
                );
            }
            let index = u8::try_from(index).expect("a face has fewer than 256 abilities");
            let activate = Stimulus::Try(Action::activate(P0, source_name(def, place), index));

            // Abilities skipped by the first pass: zero-mana and X-cost abilities.
            if price.x != 0 || (price.is_zero() && power.is_none()) {
                let mut exact =
                    Opening::new(def, place, format!("pay exactly for ability {index}"));
                exact.fund(def, &resources);
                exact.stimuli.push(activate);
                if ability.graveyard_copy(face).is_some() {
                    exact.stimuli.push(Stimulus::Hold);
                }
                openings.push(exact);

                if fixed.generic > 0
                    && power.is_none()
                    && def.name != names::LEONIN_SCIMITAR
                    && let Some(sources) = spare_sources(fixed)
                {
                    let mut spare =
                        Opening::new(def, place, format!("spend one mana after ability {index}"));
                    spare.fund(def, &sources);
                    admit_spare(&mut spare, def, &sources);
                    spare.stimuli.push(activate);
                    spare.cast(def, P0, names::LEONIN_SCIMITAR);
                    spare.stimuli.push(Stimulus::Quiet);
                    openings.push(spare);
                }
            }

            // A `{T}` ability (including `{T}, Sacrifice`, where sacrifice removes the source
            // before the snapshot) cannot be activated while its source is tapped.
            if all_battlefield_tap && ability.cost().does(CostAction::Tap) {
                let mut tapped = Opening::new(
                    def,
                    place,
                    format!("cannot activate ability {index} while tapped"),
                );
                let upkeep = ability.timing() == Timing::YourUpkeep;
                let step = if upkeep {
                    TurnStep::Upkeep
                } else {
                    TurnStep::PrecombatMain
                };
                tapped.start = tapped.start.at(TURN, P0, step);
                tapped.fund(def, &resources);
                let mine = &mut tapped.start.setup.players[P0.index()];
                let mut board = mine.permanents.to_vec();
                for source in board.iter_mut().filter(|p| p.card == def.name) {
                    source.tapped = true;
                }
                mine.permanents = Vec::leak(board);
                tapped.stimuli = Vec::new();
                if upkeep {
                    tapped.stimuli.push(Stimulus::PassPriorityTo(P0));
                }
                tapped.stimuli.extend([
                    Stimulus::Act(ME.can_activate(source_name(def, place), false)),
                    Stimulus::Keep,
                ]);
                openings.push(tapped);
            }
        }
    }
    append_aura_activation_openings(def, openings);
    contrasts::append_power_and_condition_openings(def, openings);
    contrasts::append_sacrifice_cost_openings(def, openings);
}

/// Additional activation-cost openings appended at the very end of `late_openings()` so
/// existing scenario numbers in `followed_positions()` and earlier `late_openings()` stay
/// unchanged.
pub(in crate::derive) fn late_activation_cost_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut openings = Vec::new();
    late_contrasts::append_late_power_openings(def, &mut openings);
    late_contrasts::append_late_sacrifice_cost_openings(def, &mut openings);
    late_contrasts::append_discard_cost_openings(def, &mut openings);
    targeted::append_targeted_and_self_cost_openings(def, &mut openings);
    openings
}

/// Auras cannot stay on the battlefield unattached, so cast them onto a creature from hand
/// to exercise their own and granted activated abilities' mana costs.
fn append_aura_activation_openings(def: &'static CardDef, openings: &mut Vec<Opening>) {
    let front = def.front();
    if front.subtypes.read(&Words::NONE).contains(Subtype::Aura) && front.cost.x == 0 {
        let Some(cast_lands) = lands_for_mana_spent(front.cost, ManaCost::NONE) else {
            return;
        };
        let host = props::VANILLA.card;
        let own = front
            .abilities
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                a.kind() == AbilityKind::Activated && a.zones().contains(Zone::Battlefield)
            })
            .map(|(i, a)| {
                let ix = u8::try_from(i).expect("a face has fewer than 256 abilities");
                (false, ix, a, Action::activate(P0, def.name, ix))
            });
        let granted = front
            .grants
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                a.kind() == AbilityKind::Activated && a.zones().contains(Zone::Battlefield)
            })
            .map(|(i, a)| {
                let ix = u8::try_from(i).expect("a face has fewer than 256 grants");
                (true, ix, a, Action::activate_granted(P0, host, ix))
            });
        for (is_grant, ix, ability, action) in own.chain(granted) {
            let fixed = ManaCost {
                x: 0,
                ..ability.cost().mana
            };
            let Some(ability_lands) = lands_for_mana_spent(fixed, ManaCost::NONE) else {
                continue;
            };
            let kind = if is_grant {
                "granted ability"
            } else {
                "ability"
            };
            let mut exact = Opening::new(
                def,
                Place::Hand,
                format!("attach and pay exactly for {kind} {ix}"),
            );
            let mut resources = cast_lands.clone();
            resources.extend(ability_lands);
            resources.push(Permanent::new(host));
            exact.fund(def, &resources);
            exact.cast(def, P0, def.name);
            exact.aim(P0, host);
            exact.stimuli.push(Stimulus::Try(action));
            openings.push(exact);

            if fixed.generic > 0
                && def.name != names::LEONIN_SCIMITAR
                && let Some(spare_lands) = spare_sources(fixed)
            {
                let mut spare = Opening::new(
                    def,
                    Place::Hand,
                    format!("attach and spend one mana after {kind} {ix}"),
                );
                let mut resources = cast_lands.clone();
                resources.extend(spare_lands);
                resources.push(Permanent::new(host));
                spare.fund(def, &resources);
                admit_spare(&mut spare, def, &resources);
                spare.cast(def, P0, def.name);
                spare.aim(P0, host);
                spare.stimuli.push(Stimulus::Try(action));
                spare.cast(def, P0, names::LEONIN_SCIMITAR);
                spare.stimuli.push(Stimulus::Quiet);
                openings.push(spare);
            }
        }
    }
}
