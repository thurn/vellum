//! The recipes that make a replacement ability's event happen.

use vellum_card::{
    Ability, AbilityKind, Act, Behavior, CardDef, CounterKind, Departure, Effect, Filter, Node,
    Replaced, Seat, TargetKind,
};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent};

use super::{Opening, Recipe, players};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place};
use crate::{names, props};

/// Each of `seats` does `act`.
fn each_does(seats: &[Seat], act: Act) -> Vec<Recipe> {
    seats.iter().map(|&seat| Recipe::Act(seat, act)).collect()
}

/// The recipes that put a card matching `filter` into `zone`. `witness::effects` cycles a card,
/// which `PutIntoNotCycled` leaves alone, so both replacements share these.
fn put_into(filter: &'static Filter, zone: Zone) -> Vec<Recipe> {
    match zone {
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
        Zone::Nowhere | Zone::Merged | Zone::Outside | Zone::Ante | Zone::Command => vec![],
    }
}

/// Exhaustive for the same reason as `trigger`. There is no event for `Replaced::None`.
#[allow(clippy::too_many_lines, reason = "one arm per kind of event")]
pub(super) fn replacement(event: Replaced) -> Vec<Recipe> {
    match event {
        // No static ability replaces how the next objects enter. An instruction transforms the source, which the recipes of its ability reach. No recipe
        // flips a coin yet: a card's own scenarios do. The generated openings turn the source face
        // up (`permanents::add`). Nor does one have an opponent face a villainous choice, which
        // takes another card.
        Replaced::None
        // Its openings come late ([`super::extra_turns`]).
        | Replaced::BeginExtraTurn(_)
        | Replaced::ThisTransforms
        // An instruction attaches the source, which the recipes of its ability reach too.
        | Replaced::ThisAttaches(_)
        | Replaced::ThisTurnedFaceUp
        | Replaced::NextEnter(_)
        | Replaced::Learn
        | Replaced::Planeswalk
        | Replaced::VillainousChoice(_)
        | Replaced::CoinFlips { .. } => vec![],
        Replaced::Discarded => vec![Recipe::Discard(P0, Filter::Any)],
        // The opponent's spell or ability has the card's owner, or the source's controller,
        // discard. The source's controller has a card discard them a card.
        Replaced::DiscardedByOpponent
        | Replaced::ControllerDiscardsByOpponent
        | Replaced::ControllerDiscardsByEffect => vec![Recipe::DiscardedByOpponent],
        Replaced::BeginTurn
        | Replaced::BeginStep(_)
        | Replaced::ThisUntapsInUntapStep
        | Replaced::UntapsInUntapStep(_) => {
            vec![Recipe::BeginTurnWithTappedSource]
        }
        Replaced::ThisEnters | Replaced::ThisEntersUnpaid => vec![Recipe::PlaySource],
        Replaced::Draw(whose, _) | Replaced::DrawOfAny(whose) => {
            players(whose).iter().copied().map(Recipe::Draw).collect()
        }
        Replaced::PutInto(filter, zone) | Replaced::PutIntoNotCycled(filter, zone) => {
            put_into(filter, zone)
        }
        // The source deals the damage in combat.
        Replaced::Dies(filter) if filter.reads_damaged_by() => {
            vec![Recipe::Attack(P0), Recipe::Attack(P1)]
        }
        Replaced::Dies(_) | Replaced::OtherDies(_)
        | Replaced::Destroyed(_)
        | Replaced::DestroyedMatching(_) => {
            vec![Recipe::Destroy(P0), Recipe::Destroy(P1)]
        }
        // The source itself put into a graveyard: removed from the battlefield, or discarded.
        Replaced::ThisPutInto(Zone::Graveyard) => vec![
            Recipe::RemoveSource,
            Recipe::Destroy(P0),
            Recipe::Discard(P0, Filter::Any),
        ],
        Replaced::ThisDies | Replaced::ThisLeaves => vec![Recipe::Destroy(P1), Recipe::RemoveSource],
        Replaced::ThisPutInto(_) => vec![Recipe::RemoveSource],
        Replaced::Enters { not_cast: true, .. }
        | Replaced::EntersNotCastFromHand(_) | Replaced::EntersPlayed(_)
        | Replaced::EntersFor { .. }
        | Replaced::EntersFromExile(_) => {
            vec![Recipe::ReturnCreature]
        }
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
        // Damage to a player: a burn spell, or an attack by either side. It makes them lose life too.
        Replaced::DamageTo(_) | Replaced::LifeReducedToZeroOrLess | Replaced::LoseLife(_) => {
            vec![Recipe::DamagePlayer, Recipe::Attack(P0), Recipe::Attack(P1)]
        }
        // Damage to the card itself: a burn spell, or combat with the card in it.
        Replaced::DamageToThis | Replaced::NoncombatDamageToThis => vec![
            Recipe::DamageCreature,
            Recipe::Attack(P0),
            Recipe::Attack(P1),
        ],
        // Damage to a planeswalker of its controller's: the opponent attacks it.
        Replaced::AllLoyaltyFromDamage(_) => vec![Recipe::Attack(P1)],
        Replaced::Tokens { .. }
        | Replaced::TokensOfSubtype { .. }
        | Replaced::TokensOfSubtypes(_) => {
            vec![Recipe::CreateTokens(P0), Recipe::CreateTokens(P1)]
        }
        // A spell of the player's has them mill, or gain life.
        Replaced::Mill(whose) => players(whose)
            .iter()
            .map(|&player| Recipe::MillBatch(player, Filter::Any))
            .collect(),
        Replaced::GainLife(whose) => players(whose)
            .iter()
            .copied()
            .map(Recipe::GainLife)
            .collect(),
        // So does one of the other player's own, and lifelink in combat.
        Replaced::GainLifeByOwnSpellOrAbility => {
            vec![Recipe::GainLife(P0), Recipe::GainLife(P1)]
        }
        // Damage makes a player lose life, in a turn of either player.
        Replaced::LosingGame(_) => vec![Recipe::LethalDamage],
        // A creature of the player's explores as it enters.
        Replaced::CounteredByYou => vec![Recipe::Act(P0, Act::CountersSpell)],
        Replaced::Explore(_) => [Act::ExploresLand, Act::ExploresNonland]
            .map(|act| Recipe::Act(P0, act))
            .to_vec(),
        Replaced::RollDie(whose) => (players(whose).iter().copied())
            .map(Recipe::RollDie)
            .collect(),
        // The player casts a spell and copies it.
        Replaced::CopySpell(whose) => (players(whose).iter().copied())
            .map(Recipe::CopySpell)
            .collect(),
        Replaced::Proliferate(whose) => each_does(players(whose), Act::Proliferates),
        Replaced::Surveil(whose) => each_does(players(whose), Act::Surveil),
        Replaced::Scry(whose) => each_does(players(whose), Act::Scry),
        Replaced::SearchLibrary(whose) => each_does(players(whose), Act::SearchOwnLibrary),
        // A planeswalker entering puts its loyalty counters on it by an effect.
        Replaced::Counters { .. } => vec![Recipe::CastPlaneswalker],
        // Only a modular creature dying makes these, and only an ability that says so has a creature
        // connive, which no recipe of the card's own does.
        // No recipe starts a main phase with rad counters on its player either.
        Replaced::ModularCounters(_) | Replaced::Connive(_) | Replaced::RadiationLoss => Vec::new(),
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

/// Late replacement openings appended at the end of `late_openings` so earlier scenario numbers
/// stay unchanged.
pub(in crate::derive) fn extra_replacement_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    combat_exiled_instead_openings(def, &mut out);
    counter_replacement_openings(def, &mut out);
    super::extra_turns::openings(def, &mut out);
    out
}

/// For a spell with `Effect::ExiledInstead { of: Departure::Dying, .. }` whose target filter
/// requires an attacking or blocking creature (such as Elspeth's Smite), advance to P1's
/// declare-attackers step so P1 attacks with a boosted Gurmag Angler, cast the spell on it,
/// and bounce it with Boomerang before it dies.
fn combat_exiled_instead_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::BOOMERANG || def.name == names::GURMAG_ANGLER {
        return;
    }
    let has_combat_dying = def.front().abilities.iter().any(|ability| {
        if ability.kind() != AbilityKind::Spell {
            return false;
        }
        let dying = matches!(ability.body(), Behavior::Data(effect) if effect.any(&|e| {
            matches!(e, Effect::ExiledInstead { of: Departure::Dying, .. })
        }));
        let combat_target = ability.targets().iter().any(|t| {
            let mut found = false;
            t.filter.walk(&mut |node| {
                if matches!(
                    node,
                    Node::Filter(Filter::Attacking | Filter::Blocking | Filter::InCombatWith(..))
                ) {
                    found = true;
                }
            });
            found
        });
        dying && combat_target
    });
    if !has_combat_dying {
        return;
    }
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "bounce a surviving attacker after combat exile-if-would-die",
    );
    let setup = &mut opening.start.setup.players[P1.index()];
    let mut permanents = setup.permanents.to_vec();
    permanents.push(Permanent::new(names::GURMAG_ANGLER).counters(CounterKind::PlusOne, 10));
    setup.permanents = Vec::leak(permanents);
    opening.admit(def, names::GURMAG_ANGLER);
    opening.permanent(P0, names::ISLAND);
    opening.permanent(P0, names::ISLAND);
    opening.stimuli.extend([
        Stimulus::PassUntil(LAST_TURN, TurnStep::DeclareBlockers),
        Stimulus::PassPriorityTo(P0),
        Stimulus::Try(Action::cast(P0, def.name)),
    ]);
    opening.aim(P0, names::GURMAG_ANGLER);
    opening.stimuli.push(Stimulus::PassPriorityTo(P0));
    opening.cast(def, P0, names::BOOMERANG);
    opening.aim(P0, names::GURMAG_ANGLER);
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// Follow a `Replaced::Counters` replacement ability with counter-placing events that expose
/// the changed total, the affected filter, and the counter kind:
/// 1) Put a `+1/+1` counter on P0's creature (`Implement of Ferocity` -> `props::VANILLA`).
/// 2) Put a `+1/+1` counter on P1's creature (`Implement of Ferocity` -> `props::FLIER`).
/// 3) Put a `-1/-1` counter on P0's 3/3 creature (`Scar` -> `props::GREEN_WHITE_CREATURE`).
fn counter_replacement_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let Place::Battlefield(face_ix) = place else {
            continue;
        };
        let has_counter_replacement = def.face(face_ix).abilities.iter().any(|ability| {
            ability
                .replacement()
                .is_some_and(|r| matches!(r.replaces, Replaced::Counters { .. }))
        });
        if !has_counter_replacement {
            continue;
        }
        if def.name != names::IMPLEMENT_OF_FEROCITY {
            for (target, label) in [
                (
                    props::VANILLA.card,
                    "put +1/+1 counter on own creature under counter replacement",
                ),
                (
                    props::FLIER.card,
                    "put +1/+1 counter on opponent's creature under counter replacement",
                ),
            ] {
                let mut opening = Opening::new(def, place, label);
                opening.permanent(P0, props::VANILLA.card);
                opening.admit(def, props::VANILLA.card);
                opening.permanent(P0, names::IMPLEMENT_OF_FEROCITY);
                opening.admit(def, names::IMPLEMENT_OF_FEROCITY);
                opening.permanent(P0, names::FOREST);
                opening.stimuli.push(Stimulus::Try(Action::activate(
                    P0,
                    names::IMPLEMENT_OF_FEROCITY,
                    0,
                )));
                opening.aim(P0, target);
                opening.stimuli.push(Stimulus::Keep);
                out.push(opening);
            }
        }
        if def.name != names::SCAR {
            let mut opening = Opening::new(
                def,
                place,
                "put -1/-1 counter on own creature under counter replacement",
            );
            opening.permanent(P0, props::GREEN_WHITE_CREATURE.card);
            opening.admit(def, props::GREEN_WHITE_CREATURE.card);
            opening.permanent(P0, names::SWAMP);
            opening.cast(def, P0, names::SCAR);
            opening.aim(P0, props::GREEN_WHITE_CREATURE.card);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
}
