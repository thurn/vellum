//! The recipes that make a replacement ability's event happen.

use vellum_card::{
    Ability, AbilityKind, Behavior, CardDef, CounterKind, Departure, Effect, Filter, Replaced,
    TargetKind,
};
use vellum_engine::Zone;
use vellum_scenario::{Action, P0, P1, Permanent};

use super::{Opening, Recipe, players};
use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::names;

/// Exhaustive for the same reason as `trigger`. There is no event for `Replaced::None`.
pub(super) fn replacement(event: Replaced) -> Vec<Recipe> {
    match event {
        Replaced::None => vec![],
        Replaced::Discarded => vec![Recipe::Discard(P0, Filter::Any)],
        Replaced::BeginTurn => vec![Recipe::BeginTurnWithTappedSource],
        Replaced::ThisEnters => vec![Recipe::PlaySource],
        Replaced::Draw(whose, _) | Replaced::DrawOfAny(whose) => {
            players(whose).iter().copied().map(Recipe::Draw).collect()
        }
        Replaced::PutInto(filter, zone) => match zone {
            Zone::Graveyard => vec![
                Recipe::Destroy(P0),
                Recipe::Discard(P0, *filter),
                Recipe::Discard(P1, *filter),
            ],
            Zone::Library => vec![Recipe::GainLife(P0), Recipe::GainLife(P1)],
            Zone::Hand => vec![Recipe::RemoveSource, Recipe::Draw(P0)],
            Zone::Battlefield => vec![Recipe::Cast(P0, *filter, zone, 1), Recipe::ReturnCreature],
            Zone::Exile => vec![Recipe::ExileCreature],
            Zone::Stack => vec![Recipe::Cast(P0, *filter, zone, 1)],
            Zone::Nowhere | Zone::Merged | Zone::Command => vec![],
        },
        // The source itself put into a graveyard: removed from the battlefield, or discarded.
        Replaced::ThisPutInto(Zone::Graveyard) => vec![
            Recipe::RemoveSource,
            Recipe::Destroy(P0),
            Recipe::Discard(P0, Filter::Any),
        ],
        Replaced::ThisPutInto(_) => vec![Recipe::RemoveSource],
        Replaced::Enters { not_cast: true, .. } => vec![Recipe::ReturnCreature],
        Replaced::Enters {
            objects,
            not_cast: false,
        } => vec![
            Recipe::Cast(P0, *objects, Zone::Battlefield, 1),
            Recipe::PlayLand(P0, *objects),
            Recipe::ReturnCreature,
        ],
        Replaced::Damage(_) => vec![
            Recipe::DamagePlayer,
            Recipe::DamageCreature,
            Recipe::Attack(P0),
            Recipe::Attack(P1),
        ],
        // Damage to a player: a burn spell, or an attack by either side.
        Replaced::DamageTo(_) => vec![Recipe::DamagePlayer, Recipe::Attack(P0), Recipe::Attack(P1)],
        Replaced::Tokens { .. } => vec![Recipe::CreateTokens(P0), Recipe::CreateTokens(P1)],
        // A planeswalker entering puts its loyalty counters on it by an effect.
        Replaced::Counters { .. } => vec![Recipe::CastPlaneswalker],
    }
}

/// Late openings that distinguish `Effect::ExiledInstead`'s `Departure::Dying` ("if it would
/// die this turn, exile it instead") from `Departure::Leaving` ("if it would leave the
/// battlefield, exile it instead") by bouncing the affected creature with Boomerang.
pub(in crate::derive) fn exiled_instead_openings(def: &'static CardDef) -> Vec<Opening> {
    if def.name == names::BOOMERANG {
        return Vec::new();
    }
    let mut out = Vec::new();
    let has_departure = |ability: &Ability, want: Departure| {
        matches!(ability.body(), Behavior::Data(effect) if effect.any(&|e| {
            matches!(e, Effect::ExiledInstead { of, .. } if *of == want)
        }))
    };
    let targets_creature = |ability: &Ability| {
        ability.targets().iter().any(|t| {
            matches!(
                t.kind,
                TargetKind::Permanent
                    | TargetKind::PermanentOrPlayer
                    | TargetKind::SpellOrPermanent
            )
        })
    };
    if def.front().abilities.iter().any(|a| {
        a.kind() == AbilityKind::Spell && targets_creature(a) && has_departure(a, Departure::Dying)
    }) {
        let mut opening = Opening::new(
            def,
            Place::Hand,
            "bounce a surviving creature after exile-if-would-die",
        );
        let setup = &mut opening.start.setup.players[P1.index()];
        let mut permanents = setup.permanents.to_vec();
        permanents.push(Permanent::new(names::GURMAG_ANGLER).counters(CounterKind::PlusOne, 10));
        setup.permanents = Vec::leak(permanents);
        opening.admit(def, names::GURMAG_ANGLER);
        opening.permanent(P0, names::ISLAND);
        opening.permanent(P0, names::ISLAND);
        opening
            .stimuli
            .push(Stimulus::Try(Action::cast(P0, def.name)));
        opening.aim(P0, names::GURMAG_ANGLER);
        opening.cast(def, P0, names::BOOMERANG);
        opening.aim(P0, names::GURMAG_ANGLER);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
    for (index, ability) in def.front().abilities.iter().enumerate() {
        if ability.kind() == AbilityKind::Activated
            && ability.zones().contains(Zone::Graveyard)
            && has_departure(ability, Departure::Leaving)
            && let Ok(index) = u8::try_from(index)
        {
            let mut opening = Opening::new(
                def,
                Place::Graveyard,
                "bounce permanent after graveyard exile-if-would-leave",
            );
            opening.permanent(P0, names::ISLAND);
            opening.permanent(P0, names::ISLAND);
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, def.name, index)));
            opening.cast(def, P0, names::BOOMERANG);
            opening.aim(P0, def.name);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
    out
}
