//! Last openings for static abilities and for permission to attack past blockers: who a static
//! ability is about, whether it stops a keyword that is given later, and which creature can't be
//! blocked. The generator plays these after every other opening of the card, so the numbers of
//! the scenarios before them stay the same.

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, Amount, Behavior, BlockedBy, CardDef, Castings, Condition, Effect, Face,
    FaceIx, Filter, Governed, Keywords, LayerSpec, Modification, Node, Objects, Protection,
    SpellCost, TriggerEvent, Types,
};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent};

use super::modification::PROTECTION_CASES;
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::derive::recipe::{self, Opening, matches, open_recipe, plain_cards, source_name};
use crate::{CARDS, names, props};

mod affected;
mod bans;
mod board;
mod groups;
mod rules;
mod thresholds;
mod untap_lock;

/// The openings that the generator plays last of all: those that show a condition's number,
/// which permanents an ability changes, and which creature may not attack or block.
pub(in crate::derive) fn last_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for place in Place::of(def) {
        thresholds::openings(def, place, &mut out);
        affected::openings(def, place, &mut out);
        bans::openings(def, place, &mut out);
        rules::openings(def, place, &mut out);
        untap_lock::openings(def, place, &mut out);
        groups::openings(def, place, &mut out);
    }
    out
}

pub(in crate::derive) fn openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for place in Place::of(def) {
        match place {
            Place::Hand => from_hand(def, &mut out),
            Place::Battlefield(ix) => {
                for (i, ability) in def.face(ix).abilities.iter().enumerate() {
                    if let Some(layer) = ability.layer() {
                        out.extend(keyword_given_later(def, place, layer));
                        out.extend(beside_a_noncreature(def, place, layer));
                    }
                    if let Some(Governed::BlockedBy {
                        attackers: Objects::This,
                        by: BlockedBy::Matching(_) | BlockedBy::OnlyMatching(_),
                    }) = ability.rule().map(|rule| rule.what)
                    {
                        refused_blocker(def, place, ability, &mut out);
                    }
                    if makes_target_unblockable(ability)
                        && ability
                            .trigger()
                            .is_some_and(|t| t.event == TriggerEvent::Attacks && !t.delayed)
                    {
                        out.extend(unblockable_partner_alone(def, place, i));
                    }
                }
            }
            _ => {}
        }
    }
    out
}

fn from_hand(def: &'static CardDef, out: &mut Vec<Opening>) {
    let front = def.front();
    for ability in front.abilities {
        if let Some(layer) = ability.layer() {
            match (layer.affected, layer.condition) {
                (Objects::AttachedTo, _) if front.types.contains(Types::ENCHANTMENT) => {
                    out.extend(granted_to_no_other(def, layer));
                    enchanted_against_color(def, layer, out);
                }
                (Objects::This, Some(Condition::Paid(kind))) => {
                    let option = front.casting.iter().position(|o| o.kind() == Some(kind));
                    out.extend(option.and_then(|i| cast_for_option(def, i)));
                }
                _ => {}
            }
        }
        if makes_target_unblockable(ability) {
            out.extend(unblockable_by_casting(def, front, ability));
        }
        if ability.kind() == AbilityKind::Spell {
            out.extend(own_reduction_in_combat(def, ability));
        }
    }
}

/// An Aura that gives an activated ability: with the mana and an untapped creature to activate
/// it, only the enchanted creature has it. The openings that activate the ability first leave
/// too little mana for a second creature to show whether it has the ability too.
fn granted_to_no_other(def: &'static CardDef, layer: &LayerSpec) -> Option<Opening> {
    let granted = layer.modifications.iter().find_map(|m| match m {
        Modification::Grant(ix) => def
            .front()
            .grants
            .get(ix.index())
            .filter(|g| g.kind() == AbilityKind::Activated),
        _ => None,
    })?;
    let mut opening = Opening::new(def, Place::Hand, "enchant one of two creatures able to pay");
    let (wearer, other) = (props::VANILLA.card, props::GREEN_CREATURE.card);
    if [wearer, other].contains(&def.name) {
        return None;
    }
    opening.permanent(P0, wearer);
    opening.permanent(P0, other);
    let price = granted.cost().mana;
    let basics = [
        names::PLAINS,
        names::ISLAND,
        names::SWAMP,
        names::MOUNTAIN,
        names::FOREST,
        names::WASTES,
    ];
    for (land, count) in basics.into_iter().zip(price.symbols) {
        for _ in 0..count {
            opening.permanent(P0, land);
        }
    }
    for _ in 0..price.generic {
        opening.permanent(P0, names::ISLAND);
    }
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    opening.aim(P0, wearer);
    opening.stimuli.push(Stimulus::Act(Action::assert(
        Assertion::ActivationAvailable {
            player: P0,
            card: other,
            available: false,
        },
    )));
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// An Aura that gives protection from a color: the enchanted creature attacks a player whose one
/// untapped creature has that color, and which can't block it (CR 702.16f). Without the
/// protection that player is asked whether to block.
fn enchanted_against_color(def: &'static CardDef, layer: &LayerSpec, out: &mut Vec<Opening>) {
    let colors = layer.modifications.iter().find_map(|m| match *m {
        Modification::AddProtection(Protection::ColorWords(words)) => {
            Some(words.read(&Words::NONE))
        }
        _ => None,
    });
    let Some(colors) = colors else { return };
    for &(color, name, blocker, ..) in PROTECTION_CASES {
        if !colors.contains(color) || def.name == props::VANILLA.card {
            continue;
        }
        let mut opening = Opening::new(
            def,
            Place::Hand,
            format!("attack a {name} blocker with the enchanted creature"),
        );
        opening.permanent(P0, props::VANILLA.card);
        only_untapped_blocker(def, &mut opening, Permanent::new(blocker));
        opening
            .stimuli
            .push(Stimulus::Try(Action::cast(P0, def.name)));
        opening.aim(P0, props::VANILLA.card);
        attack(&mut opening);
        out.push(opening);
    }
}

/// Cast for the option a static ability asks about ("if its dash cost was paid"), and stop once
/// the permanent is on the battlefield, before the end step takes it away again. A card with an
/// ability of its own for a later step has no other opening that stops there.
fn cast_for_option(def: &'static CardDef, option: usize) -> Option<Opening> {
    let index = u8::try_from(option).ok()?;
    let mut opening = Opening::new(
        def,
        Place::Hand,
        format!("cast for option {index} and stop with the stack empty"),
    );
    opening.stimuli.extend([
        Stimulus::Try(Action::Cast {
            player: P0,
            card: def.name,
            face: FaceIx::FRONT,
            costs: Castings::only(index),
        }),
        Stimulus::Keep,
        Stimulus::Quiet,
    ]);
    Some(opening)
}

/// A spell that costs less for each permanent of a kind you control and can be cast only in
/// combat, as it targets an attacker or a blocker: it is cast there with one such permanent.
fn own_reduction_in_combat(def: &'static CardDef, spell: &Ability) -> Vec<Opening> {
    let counted = def.front().abilities.iter().find_map(|a| {
        let Governed::SpellCosts {
            change:
                SpellCost::LessBy(Amount::Count(Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                })),
            ..
        } = a.rule()?.what
        else {
            return None;
        };
        a.zones().contains(Zone::Stack).then_some(*filter)
    });
    let Some(filter) = counted else {
        return Vec::new();
    };
    let Some(partner) = find_card(def, |card| matches(filter, card, P0, Zone::Battlefield)) else {
        return Vec::new();
    };
    recipe::attacker_targets(Place::Hand, spell)
        .into_iter()
        .filter_map(|recipe| {
            let mut opening = open_recipe(def, Place::Hand, recipe)?;
            opening.permanent(P0, partner);
            opening.admit(def, partner);
            opening.label = format!("{} with {partner} to count", opening.label);
            Some(opening)
        })
        .collect()
}

/// "Creatures your opponents control lose trample and can't have or gain trample": the opponent
/// gives a creature of theirs the keyword after the ability began to apply. A definition that
/// only takes the keyword away, or that is about other permanents, leaves the creature with it.
fn keyword_given_later(def: &'static CardDef, place: Place, layer: &LayerSpec) -> Option<Opening> {
    let keywords = layer.modifications.iter().find_map(|m| match *m {
        Modification::CantHaveKeywords(keywords) => Some(keywords),
        _ => None,
    })?;
    let spell = crate::derive::partner_cards()
        .iter()
        .find(|card| card.name != def.name && only_gives_keyword(card, keywords))?;
    let mut opening = Opening::new(
        def,
        place,
        format!("{} gives an opponent's creature the keyword", spell.name),
    );
    opening.own_turn(P1);
    recipe::add_lands_for(&mut opening, P1, spell.name, 1);
    opening.cast(def, P1, spell.name);
    opening.aim(P1, props::FLIER.card);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// "Artifact creatures you control have haste": a permanent that is all of that but a creature
/// has no haste, which a definition about every artifact you control gives it.
fn beside_a_noncreature(def: &'static CardDef, place: Place, layer: &LayerSpec) -> Option<Opening> {
    let Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(parts),
    } = layer.affected
    else {
        return None;
    };
    let creature = Filter::Types(Types::CREATURE);
    let gives_keywords = layer
        .modifications
        .iter()
        .any(|m| matches!(m, Modification::AddKeywords(_)));
    let other_type = parts
        .iter()
        .any(|part| *part != creature && matches!(part, Filter::Types(_)));
    if !gives_keywords || !other_type || !parts.contains(&creature) {
        return None;
    }
    let partner = find_card(def, |card| {
        !card.front().types.contains(Types::CREATURE)
            && parts
                .iter()
                .filter(|part| **part != creature)
                .all(|&part| matches(part, card, P0, Zone::Battlefield))
    })?;
    let mut opening = Opening::new(def, place, format!("beside {partner}, not a creature"));
    opening.permanent(P0, partner);
    opening.admit(def, partner);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Whether `card` is an instant or sorcery that only modifies one target creature until end of
/// turn, giving it each of `keywords`, and has nothing else to ask.
fn only_gives_keyword(card: &CardDef, keywords: Keywords) -> bool {
    let face = card.front();
    let [spell] = face.abilities else {
        return false;
    };
    // A filter reads "you" as player 0, though player 1 casts the spell on their own creature.
    let accepts_own_creature = |filter: Filter| {
        CARDS
            .get(props::FLIER.card)
            .is_some_and(|flier| matches(filter, flier, P0, Zone::Battlefield))
    };
    face.types.intersects(Types::INSTANT.union(Types::SORCERY))
        && face.cost.x == 0
        && face.casting.is_empty()
        && face.cast_condition.is_none()
        && !face.is_legendary_spell()
        && card.faces.len() == 1
        && spell.kind() == AbilityKind::Spell
        && spell.modes().is_none()
        && matches!(spell.targets(), [target] if accepts_own_creature(target.filter))
        && matches!(spell.body(), Behavior::Data(Effect::Modify { modifications, .. })
        if modifications.iter().any(|m| {
            matches!(m, Modification::AddKeywords(given) if given.contains(keywords))
        }))
}

/// "Can't be blocked by [creatures]" or "except by [creatures]": the source attacks a player
/// whose one untapped creature may not block it, so that player is asked nothing, and then one
/// whose creature may. In the ordinary positions some creature may always block, so a definition
/// without the restriction asks the same question.
fn refused_blocker(def: &'static CardDef, place: Place, ability: &Ability, out: &mut Vec<Opening>) {
    let Some(Governed::BlockedBy { by, .. }) = ability.rule().map(|rule| rule.what) else {
        return;
    };
    let (filter, refuses) = match by {
        BlockedBy::Matching(filter) => (*filter, true),
        BlockedBy::OnlyMatching(filter) => (*filter, false),
        _ => return,
    };
    let source = source_name(def, place);
    let Some(face) = place_face(def, place) else {
        return;
    };
    // A creature that could block the source but for the restriction.
    let shadow = face.keywords.contains(Keywords::SHADOW);
    let able = |card: &CardDef| {
        let front = card.front();
        front.types.contains(Types::CREATURE)
            && front.keywords.contains(Keywords::SHADOW) == shadow
            && (!face.keywords.contains(Keywords::FLYING)
                || front
                    .keywords
                    .intersects(Keywords::FLYING.union(Keywords::REACH)))
            && !front.abilities.iter().any(|a| a.rule().is_some())
            && !front.keywords.contains(Keywords::CANT_BLOCK)
    };
    for (matching, words) in [
        (refuses, "a creature that can't block it"),
        (!refuses, "a creature that can block it"),
    ] {
        let Some(blocker) = find_card(def, |card| {
            able(card) && matches(filter, card, P1, Zone::Battlefield) == matching
        }) else {
            continue;
        };
        let mut opening = Opening::new(def, place, format!("attack into {words}"));
        only_untapped_blocker(def, &mut opening, Permanent::new(blocker));
        if let Some(crew) = face.abilities.iter().position(Ability::is_crew) {
            opening.permanent(P0, names::GURMAG_ANGLER);
            opening.admit(def, names::GURMAG_ANGLER);
            let Ok(crew) = u8::try_from(crew) else {
                continue;
            };
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, source, crew)));
        }
        attack(&mut opening);
        out.push(opening);
    }
}

/// Whether `ability` says that its target can't be blocked this turn.
fn makes_target_unblockable(ability: &Ability) -> bool {
    !ability.targets().is_empty()
        && matches!(ability.body(), Behavior::Data(effect) if effect.any(&|e| {
            matches!(e, Effect::ChangeRule { rule, .. }
                if matches!(rule.what, Governed::BeBlocked(objects) if objects != Objects::This))
        }))
}

/// "Whenever this creature attacks, another target attacking creature can't be blocked": once
/// the ability has resolved, the source returns to its owner's hand, so the target attacks
/// alone and nobody is asked to block it. While both attack, a block of the source has to say
/// which attacker it is for, which no exported scenario does.
fn unblockable_partner_alone(def: &'static CardDef, place: Place, i: usize) -> Option<Opening> {
    let face = place_face(def, place)?;
    if !face.types.contains(Types::CREATURE) || def.name == names::BOOMERANG {
        return None;
    }
    let partner = props::GREEN_CREATURE.card;
    let mut opening = Opening::new(
        def,
        place,
        format!("ability {i} on an attacker that then attacks alone"),
    );
    opening.permanent(P0, partner);
    two_untapped_blockers(def, &mut opening);
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::DeclareAttackers),
        Stimulus::PassPriorityTo(P0),
    ]);
    opening.cast(def, P0, names::BOOMERANG);
    opening.aim(P0, source_name(def, place));
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// A spell, or a permanent as it enters, that says a target creature can't be blocked this turn:
/// a creature of player 0's attacks two untapped creatures alone, and nobody is asked to block.
/// A spell that is cast only in combat is cast once attackers are declared.
fn unblockable_by_casting(
    def: &'static CardDef,
    front: &Face,
    ability: &Ability,
) -> Option<Opening> {
    let enters = ability
        .trigger()
        .is_some_and(|t| t.event == TriggerEvent::Enters && !t.delayed);
    if ability.kind() != AbilityKind::Spell && !enters {
        return None;
    }
    let target = ability.targets().first()?;
    let attacker = [props::GREEN_CREATURE.card, props::FLIER.card]
        .into_iter()
        .find(|&name| {
            CARDS.get(name).is_some_and(|card| {
                matches(without_combat(target.filter), card, P0, Zone::Battlefield)
            })
        })?;
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "make a lone attacker unblockable before two blockers",
    );
    opening.permanent(P0, attacker);
    two_untapped_blockers(def, &mut opening);
    let mut needs_attacker = front.cast_condition.is_some();
    target.filter.walk(&mut |node| {
        needs_attacker |= matches!(node, Node::Filter(Filter::Attacking));
    });
    if needs_attacker {
        opening.stimuli.extend([
            Stimulus::PassUntil(TURN, TurnStep::DeclareAttackers),
            Stimulus::PassPriorityTo(P0),
        ]);
    }
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    // Kept until the question comes: a permanent's ability chooses its target only after the
    // permanent resolves.
    opening.stimuli.push(Stimulus::Act(Action::choose(
        P0,
        DecisionKind::Target,
        attacker,
    )));
    attack(&mut opening);
    Some(opening)
}

/// `filter` as it reads before attackers are declared: "attacking" accepts any creature.
fn without_combat(filter: Filter) -> Filter {
    match filter {
        Filter::Attacking => Filter::Any,
        Filter::All(parts) => {
            let parts = parts.iter().map(|&part| without_combat(part)).collect();
            Filter::All(Vec::leak(parts))
        }
        filter => filter,
    }
}

fn place_face(def: &'static CardDef, place: Place) -> Option<&'static Face> {
    match place {
        Place::Battlefield(ix) => Some(def.face(ix)),
        _ => None,
    }
}

/// The plainest card other than `def` that `accepts` accepts.
fn find_card(def: &CardDef, accepts: impl Fn(&CardDef) -> bool) -> Option<&'static str> {
    plain_cards()
        .chain(crate::derive::partner_cards().iter().map(|card| card.name))
        .filter(|&name| name != def.name)
        .find(|&name| CARDS.get(name).is_some_and(&accepts))
}

/// Attack with whatever can attack, and play combat to its end.
fn attack(opening: &mut Opening) {
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
        Stimulus::Keep,
    ]);
}

/// Leave player 1 with `blocker` as their only creature.
pub(super) fn only_untapped_blocker(def: &CardDef, opening: &mut Opening, blocker: Permanent) {
    let setup = &mut opening.start.setup.players[P1.index()];
    let mut permanents: Vec<Permanent> = setup
        .permanents
        .iter()
        .copied()
        .filter(|p| {
            CARDS
                .get(p.card)
                .is_some_and(|card| !card.front().types.contains(Types::CREATURE))
        })
        .collect();
    permanents.push(blocker);
    setup.permanents = Vec::leak(permanents);
    opening.admit(def, blocker.card);
}

/// Player 1's usual untapped flier and another beside it, so a definition that says "can't be
/// blocked except by two or more creatures" leaves a block to choose.
fn two_untapped_blockers(def: &CardDef, opening: &mut Opening) {
    opening.permanent(P1, names::WIND_DRAKE);
    opening.admit(def, names::WIND_DRAKE);
}
