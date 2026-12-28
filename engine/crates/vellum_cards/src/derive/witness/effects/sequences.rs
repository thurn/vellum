//! Late openings appended after earlier positions so existing scenario numbering stays intact.
//! Covers conditional permanent counts, multi-candidate opponent hand choices, exert/exile play
//! permissions, untargeted and graveyard-targeted storm copies, and payable `Unless` branches.

use std::cell::Cell;

use vellum_card::{
    Ability, AbilityIx, AbilityKind, Amount, Behavior, CardDef, Comparison, Condition, Duration,
    Effect, FaceIx, Filter, Objects, Players, Subject, Subtype, TargetKind, TriggerEvent, Types,
    Words,
};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick};

use super::has_effect;
use crate::derive::candidates::Candidates;
use crate::derive::play::{Stimulus, direct_action};
use crate::derive::position::{Place, TURN};
use crate::derive::recipe::{Opening, cast_partner, matches};
use crate::{CARDS, names, props};

pub(super) fn openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    conditional_permanent_openings(def, out);
    opponent_hand_choice_openings(def, out);
    exert_and_exile_play_openings(def, out);
    storm_openings(def, out);
    payable_unless_openings(def, out);
    super::sequences_board::openings(def, out);
}

fn is_safe_permanent(card: &CardDef) -> bool {
    let face = card.front();
    let types = face.types;
    let permanents = Types::ARTIFACT
        .union(Types::CREATURE)
        .union(Types::ENCHANTMENT)
        .union(Types::LAND);
    if !types.intersects(permanents) {
        return false;
    }
    if types.intersects(Types::PLANESWALKER.union(Types::BATTLE)) {
        return false;
    }
    if face.subtypes.read(&Words::NONE).contains(Subtype::Aura) {
        return false;
    }
    if types.contains(Types::CREATURE) && face.toughness.is_none_or(|t| t <= 0) {
        return false;
    }
    true
}

/// The partner cards with one face that [`is_safe_permanent`] accepts.
pub(super) fn safe_permanents() -> &'static Candidates {
    static SAFE: std::sync::OnceLock<Candidates> = std::sync::OnceLock::new();
    SAFE.get_or_init(|| {
        let cards = crate::derive::partner_cards().iter().copied();
        Candidates::new(
            cards
                .filter(|card| card.faces.len() == 1 && is_safe_permanent(card))
                .collect(),
        )
    })
}

/// A permanent other than `def` that `pred` accepts and that changes little in a position.
pub(super) fn find_safe_permanent(
    def: &CardDef,
    pred: impl Fn(&CardDef) -> bool,
) -> Option<&'static str> {
    find_safe_among(def, safe_permanents().cards().iter().copied(), pred)
}

/// [`find_safe_permanent`] that reads only `cards` after its preferred ones: those of
/// [`safe_permanents`] that `pred` could accept.
pub(super) fn find_safe_among(
    def: &CardDef,
    mut cards: impl Iterator<Item = &'static CardDef>,
    pred: impl Fn(&CardDef) -> bool,
) -> Option<&'static str> {
    let preferred = [
        props::ARTIFACT.card,
        props::GREEN_CREATURE.card,
        names::SANGUINE_BOND,
        names::PLAINS,
        names::FOREST,
        names::ISLAND,
    ];
    for name in preferred {
        if name != def.name
            && let Some(card) = CARDS.get(name)
            && is_safe_permanent(card)
            && pred(card)
        {
            return Some(card.name);
        }
    }
    cards
        .find(|c| c.name != def.name && pred(c))
        .map(|c| c.name)
}

pub(super) fn add_mana_lands(
    opening: &mut Opening,
    player: vellum_card::Seat,
    mana: vellum_card::ManaCost,
) {
    let basics = [
        names::PLAINS,
        names::ISLAND,
        names::SWAMP,
        names::MOUNTAIN,
        names::FOREST,
        names::WASTES,
    ];
    for (land, count) in basics.into_iter().zip(mana.symbols) {
        for _ in 0..count {
            opening.permanent(player, land);
        }
    }
    for _ in 0..mana.generic {
        opening.permanent(player, names::PLAINS);
    }
}

pub(super) fn strip_nonland_permanents(
    opening: &mut Opening,
    player: vellum_card::Seat,
    keep: Option<&str>,
) {
    let setup = &mut opening.start.setup.players[player.index()];
    let kept: Vec<_> = setup
        .permanents
        .iter()
        .copied()
        .filter(|p| {
            keep == Some(p.card)
                || CARDS
                    .get(p.card)
                    .is_some_and(|c| c.face(p.face).types.contains(Types::LAND))
        })
        .collect();
    setup.permanents = Vec::leak(kept);
}

/// Exercise both sides of a battlefield permanent-count `Effect::If` condition with a matching
/// permanent on one side and near-miss permanents of other types on the other.
fn conditional_permanent_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for (i, ability) in def.front().abilities.iter().enumerate() {
        let (place, action) = if let Some(pair) = direct_action(def, i) {
            pair
        } else if ability
            .trigger()
            .is_some_and(|t| t.event == TriggerEvent::Enters && matches!(t.subject, Subject::This))
        {
            (Place::Hand, Action::cast(P0, def.name))
        } else {
            continue;
        };
        let found = Cell::new(None);
        if let Behavior::Data(effect) = ability.body() {
            effect.any(&|e| {
                if let Effect::If { condition, .. } = *e {
                    condition.any(&|c| {
                        if let Condition::Compare(
                            Amount::Count(Objects::All {
                                zone: Zone::Battlefield,
                                filter,
                            }),
                            cmp,
                            Amount::Fixed(n),
                        ) = *c
                            && n <= 4
                            && *filter != Filter::Any
                        {
                            found.set(Some((*filter, cmp, n)));
                            return true;
                        }
                        false
                    });
                }
                found.get().is_some()
            });
        }
        let Some((filter, cmp, n)) = found.get() else {
            continue;
        };
        let Some(hit) = find_safe_permanent(def, |c| matches(filter, c, P0, Zone::Battlefield))
        else {
            continue;
        };
        let mut near_misses = Vec::new();
        for probe in [
            names::SANGUINE_BOND,
            props::ARTIFACT.card,
            props::GREEN_CREATURE.card,
        ] {
            if probe != def.name
                && probe != hit
                && let Some(card) = CARDS.get(probe)
                && !matches(filter, card, P0, Zone::Battlefield)
                && !near_misses.contains(&probe)
            {
                near_misses.push(probe);
            }
        }
        if near_misses.is_empty() {
            continue;
        }
        let keep = (place != Place::Hand).then_some(def.name);

        // Matching side: enough matching permanents to cross the threshold and no near-misses.
        let hit_count = if cmp == Comparison::Equal && n == 0 {
            1
        } else {
            usize::from(n.max(1))
        };
        let mut with_match = Opening::new(
            def,
            place,
            "play with matching permanent for conditional effect",
        );
        strip_nonland_permanents(&mut with_match, P0, keep);
        for _ in 0..hit_count {
            with_match.permanent(P0, hit);
        }
        with_match.admit(def, hit);
        with_match
            .stimuli
            .extend([Stimulus::Try(action), Stimulus::Keep]);
        out.push(with_match);

        // Near-miss side: no matching permanent (or n - 1 when n >= 2), plus near-miss types.
        let mut with_miss = Opening::new(
            def,
            place,
            "play with near-miss permanents for conditional effect",
        );
        strip_nonland_permanents(&mut with_miss, P0, keep);
        for _ in 0..usize::from(n.saturating_sub(1)) {
            with_miss.permanent(P0, hit);
        }
        (n > 1).then(|| with_miss.admit(def, hit));
        for miss in near_misses {
            with_miss.permanent(P0, miss);
            with_miss.admit(def, miss);
        }
        with_miss
            .stimuli
            .extend([Stimulus::Try(action), Stimulus::Keep]);
        out.push(with_miss);
    }
}

/// Put two distinct matching cards in the opponent's hand so a choice made by `Players::You`
/// actually prompts player 0 rather than auto-picking or letting the opponent choose.
fn opponent_hand_choice_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for (i, ability) in def.front().abilities.iter().enumerate() {
        let (place, action) = if let Some(pair) = direct_action(def, i) {
            pair
        } else if ability
            .trigger()
            .is_some_and(|t| t.event == TriggerEvent::Enters && matches!(t.subject, Subject::This))
        {
            (Place::Hand, Action::cast(P0, def.name))
        } else {
            continue;
        };
        let found = Cell::new(None);
        if let Behavior::Data(effect) = ability.body() {
            effect.any(&|e| {
                if let Effect::Choose {
                    player: Players::You,
                    among:
                        Objects::InZoneOf {
                            zone: Zone::Hand,
                            players: Players::Target(_) | Players::EachOpponent,
                            filter,
                        },
                    ..
                } = *e
                {
                    found.set(Some(filter));
                    return true;
                }
                false
            });
        }
        let Some(filter) = found.get() else {
            continue;
        };
        let mut picks = Vec::new();
        for card in crate::derive::partner_cards().iter().copied() {
            if card.name != def.name
                && card.faces.len() == 1
                && matches(filter, card, P1, Zone::Hand)
                && !picks.contains(&card.name)
            {
                picks.push(card.name);
                if picks.len() == 2 {
                    break;
                }
            }
        }
        if picks.len() < 2 {
            continue;
        }
        let mut opening = Opening::new(
            def,
            place,
            "choose among two matching cards in opponent's hand",
        );
        opening.start.setup.players[P1.index()].hand =
            Vec::leak(vec![picks[0], picks[1], names::ISLAND]);
        opening.admit(def, picks[0]);
        opening.admit(def, picks[1]);
        opening.stimuli.push(Stimulus::Try(action));
        if ability
            .targets()
            .iter()
            .any(|t| t.kind == TargetKind::Player)
        {
            opening.stimuli.push(Stimulus::Aim(Action::answer(
                P0,
                DecisionKind::Target,
                Pick::Player { player: P1 },
            )));
        }
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
        if let Filter::AnyOf(parts) = filter {
            push_any_of_hand_branches(def, place, ability, action, parts, out);
        }
    }
}

/// For a `Filter::AnyOf` opponent-hand choice, give each branch an opening whose hand has one
/// card matching only that branch (plus a non-matching Island), so dropping or swapping any
/// branch leaves nothing to choose.
fn push_any_of_hand_branches(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
    action: Action,
    parts: &[Filter],
    out: &mut Vec<Opening>,
) {
    for (idx, &part) in parts.iter().enumerate() {
        let Some(card) = crate::derive::partner_cards().iter().copied().find(|card| {
            card.name != def.name
                && card.faces.len() == 1
                && matches(part, card, P1, Zone::Hand)
                && parts
                    .iter()
                    .enumerate()
                    .all(|(j, &other)| j == idx || !matches(other, card, P1, Zone::Hand))
        }) else {
            continue;
        };
        let mut branch = Opening::new(
            def,
            place,
            format!("choose a card matching branch {idx} in opponent's hand"),
        );
        branch.start.setup.players[P1.index()].hand = Vec::leak(vec![card.name, names::ISLAND]);
        branch.admit(def, card.name);
        branch.stimuli.push(Stimulus::Try(action));
        if ability
            .targets()
            .iter()
            .any(|t| t.kind == TargetKind::Player)
        {
            branch.stimuli.push(Stimulus::Aim(Action::answer(
                P0,
                DecisionKind::Target,
                Pick::Player { player: P1 },
            )));
        }
        branch.stimuli.push(Stimulus::Keep);
        out.push(branch);
    }
}

/// Exercise `Exile` + `PermitCast` on exert reflexive triggers and on permissions lasting into
/// your next turn, casting an exiled free spell both immediately and on the following turn.
fn exert_and_exile_play_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let abilities = def.front().abilities;
    for (i, ability) in abilities.iter().enumerate() {
        let duration = Cell::new(None);
        if let Behavior::Data(effect) = ability.body() {
            effect.any(&|e| {
                if let Effect::PermitCast {
                    player: Players::You,
                    cards: Objects::Those,
                    duration: dur,
                    ..
                }
                | Effect::PermitCastFreeFor {
                    player: Players::You,
                    cards: Objects::Those,
                    duration: dur,
                    ..
                } = *e
                {
                    duration.set(Some(dur));
                    return true;
                }
                false
            });
        }
        let Some(dur) = duration.get() else {
            continue;
        };
        if !has_effect(ability, &|e| matches!(e, Effect::Exile(_))) {
            continue;
        }
        let ix = u8::try_from(i).ok().map(AbilityIx::new);
        let is_exert_reflexive =
            ix.is_some_and(|ix| abilities.iter().any(|a| a.exert_linked() == Some(Some(ix))));
        let next_turn = matches!(
            dur,
            Duration::EndOfYourNextTurn | Duration::UntilYourNextTurn
        );
        if !is_exert_reflexive && !next_turn {
            continue;
        }
        let spell = props::COLORLESS_CREATURE.card;
        let push_exile_play = |out: &mut Vec<Opening>, label: &str, pass_to: (u16, TurnStep)| {
            let mut opening = if ability.kind() == AbilityKind::Spell {
                let mut o = Opening::new(def, Place::Hand, label);
                o.cast(def, P0, def.name);
                o
            } else {
                let mut o = Opening::new(def, Place::Battlefield(FaceIx::FRONT), label);
                if !def.front().types.contains(Types::CREATURE) {
                    o.permanent(P0, props::GREEN_CREATURE.card);
                }
                o
            };
            let setup = &mut opening.start.setup.players[P0.index()];
            // A cast action names the spell but not its zone. A second copy drawn
            // next turn would let the replay cast it from hand instead of exile.
            setup.library = Vec::leak([&[spell], setup.library].concat());
            opening.stimuli.extend([
                Stimulus::PassUntil(pass_to.0, pass_to.1),
                Stimulus::CastFrom(P0, spell, Zone::Exile),
                Stimulus::Keep,
            ]);
            out.push(opening);
        };
        if is_exert_reflexive {
            push_exile_play(
                out,
                "exert and cast an exiled card this turn",
                (TURN, TurnStep::PostcombatMain),
            );
        }
        if next_turn {
            push_exile_play(
                out,
                "cast an exiled card on your next turn",
                (TURN + 2, TurnStep::PrecombatMain),
            );
        }
    }
}

/// Cast a cheap prior spell before untargeted storm spells (creating a storm copy) and before
/// graveyard-targeted storm spells with two distinct legal targets in the graveyard.
fn storm_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::LEONIN_SCIMITAR {
        return;
    }
    let front = def.front();
    let has_storm = front.abilities.iter().any(|a| {
        has_effect(a, &|e| {
            matches!(
                e,
                Effect::CopySpell {
                    spells: Objects::This,
                    count: Amount::SpellsCastBefore,
                    ..
                }
            )
        })
    });
    if !has_storm {
        return;
    }
    let targets = front.spell_ability().map_or(&[][..], Ability::targets);
    if targets.is_empty() {
        let mut opening = Opening::new(
            def,
            Place::Hand,
            "cast a prior spell then cast untargeted storm",
        );
        opening.cast(def, P0, names::LEONIN_SCIMITAR);
        opening.cast(def, P0, def.name);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
        return;
    }
    if let Some(gy_target) = targets.iter().find(|t| t.kind == TargetKind::GraveyardCard) {
        let mut gy_cards = Vec::new();
        for card in crate::derive::partner_cards().iter().copied() {
            if card.name != def.name
                && card.faces.len() == 1
                && matches(gy_target.filter, card, P0, Zone::Graveyard)
                && !gy_cards.contains(&card.name)
            {
                gy_cards.push(card.name);
                if gy_cards.len() == 2 {
                    break;
                }
            }
        }
        if gy_cards.len() == 2 {
            let mut opening = Opening::new(
                def,
                Place::Hand,
                "cast a prior spell then cast graveyard-targeted storm with two targets",
            );
            let setup = &mut opening.start.setup.players[P0.index()];
            setup.graveyard = Vec::leak([setup.graveyard, &gy_cards[..]].concat());
            opening.admit(def, gy_cards[0]);
            opening.admit(def, gy_cards[1]);
            opening.cast(def, P0, names::LEONIN_SCIMITAR);
            opening.cast(def, P0, def.name);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
}

/// Fund the opponent with enough untapped lands to cast a matching spell and pay an `Unless`
/// mana cost, exposing both the unless branch and which player is asked to pay.
fn payable_unless_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for (i, ability) in def.front().abilities.iter().enumerate() {
        let Some((place, action)) = direct_action(def, i) else {
            continue;
        };
        let Some(spell_target) = ability
            .targets()
            .iter()
            .find(|t| matches!(t.kind, TargetKind::Spell | TargetKind::SpellOrPermanent))
        else {
            continue;
        };
        let unless_mana = Cell::new(None);
        if let Behavior::Data(effect) = ability.body() {
            effect.any(&|e| {
                if let Effect::Unless { cost, .. } = *e
                    && cost.mana.total(0) > 0
                {
                    unless_mana.set(Some(cost.mana));
                    return true;
                }
                false
            });
        }
        let Some(mana) = unless_mana.get() else {
            continue;
        };
        let lead = [
            props::SORCERY.card,
            props::COLORLESS_CREATURE.card,
            props::VANILLA.card,
        ]
        .into_iter()
        .find(|&name| {
            name != def.name
                && CARDS
                    .get(name)
                    .is_some_and(|c| matches(spell_target.filter, c, P1, Zone::Stack))
        })
        .or_else(|| cast_partner(def, P1, spell_target.filter, Zone::Hand));
        let Some(lead) = lead else {
            continue;
        };
        let Some(lead_def) = CARDS.get(lead) else {
            continue;
        };
        let mut opening =
            Opening::new(def, place, "respond while opponent can pay the unless cost");
        add_mana_lands(&mut opening, P1, lead_def.front().cost);
        add_mana_lands(&mut opening, P1, mana);
        opening.hand(P1, lead);
        opening.admit(def, lead);
        opening.stimuli.extend([
            Stimulus::PassUntil(TURN + 1, TurnStep::PrecombatMain),
            Stimulus::Try(Action::cast(P1, lead)),
            Stimulus::TryRespond(P0, action),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
}
