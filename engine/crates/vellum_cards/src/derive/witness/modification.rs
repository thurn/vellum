//! Witnesses for the modifications of a resolving `Effect::Modify`, which the mutation check
//! changes one at a time (`modify_neighbours` in `crate::mutation`).

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, Colors, CounterKind, Duration, FaceIx, Filter, Modification, Node,
    Objects, Protection, TriggerEvent, Types,
};
use vellum_engine::card::{Behavior, CardDef, Effect};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent};

use super::Witness;
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN};
use crate::derive::recipe::{Opening, source_name};
use crate::{names, props};

mod duration;
mod openings;
mod shrink;
mod static_layers;

/// A 5/5 of player 1's, Gurmag Angler, whose delve does nothing on the battlefield, for a
/// modification that lowers toughness by `lowered`, with enough +1/+1 counters that it
/// survives the modification lowered by one more. The creatures of the starting positions have
/// toughness 1 or 2, so they die under "-3/-3" and under each of its neighbours, "-4/-3" and
/// "-3/-2" alike, and their final positions are the same. This one survives each of them with
/// a different power and toughness. For a card that sacrifices a creature as it is cast, as a
/// kicker may ask, player 0 has one to sacrifice, so the modification of the kicked spell meets
/// the large creature too.
const OWN_CREATURE: &[Permanent] = &[Permanent::new(props::THIEF.card)];

fn large_creature(lowered: u8, sacrifice: bool) -> &'static Witness {
    let counters = (lowered + 2).saturating_sub(5);
    let words = format!("with a large creature against -{lowered} toughness");
    Box::leak(Box::new(Witness {
        words: Box::leak(words.into_boxed_str()),
        mine: if sacrifice { OWN_CREATURE } else { &[] },
        theirs: Vec::leak(vec![
            Permanent::new(names::GURMAG_ANGLER).counters(CounterKind::PlusOne, counters),
        ]),
        hand: &[],
        theirs_graveyard: &[],
        mine_graveyard: &[],
        mine_library: &[],
        prelude: &[],
    }))
}

/// Enchanted Evening on player 0's battlefield, beside a 5/5 that can crew any Vehicle in the
/// opening, "All permanents are enchantments in addition to
/// their other types", for a modification that adds or removes card types. The mutation check
/// replaces it with one that sets them ([CR 205.1a]), and a Vehicle that "becomes an artifact
/// creature" is an artifact creature either way unless it has another card type. Under
/// Enchanted Evening it keeps that type only where the types are added.
///
/// [CR 205.1a]: https://yawgatog.com/resources/magic-rules/#R2051a
const ANOTHER_CARD_TYPE: Witness = Witness {
    words: "with every permanent an enchantment",
    mine: &[
        Permanent::new(names::ENCHANTED_EVENING),
        Permanent::new(names::GURMAG_ANGLER),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// The witnesses for the modifications of `def`'s resolving `Effect::Modify` instructions.
pub(super) fn modification_witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let (another_type, lowered) = (std::cell::Cell::new(false), std::cell::Cell::new(0u8));
    let bodies = def
        .faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .flat_map(vellum_card::Ability::data_effects);
    for effect in bodies {
        effect.any(&|e| {
            if let Effect::Modify { modifications, .. } = e {
                for modification in *modifications {
                    match modification {
                        Modification::ModifyPt(_, toughness) if *toughness < 0 => {
                            lowered.set(lowered.get().max(toughness.unsigned_abs()));
                        }
                        Modification::AddTypes(_) | Modification::RemoveTypes(_) => {
                            another_type.set(true);
                        }
                        _ => {}
                    }
                }
            }
            false
        });
    }
    let mut found = Vec::new();
    if lowered.get() > 0 {
        found.push(large_creature(
            lowered.get(),
            super::own::sacrifices_a_creature_to_cast(def),
        ));
    }
    if another_type.get() {
        found.push(&ANOTHER_CARD_TYPE);
    }
    found
}

/// Late openings for `Duration::WhileSource`, untargeted attacking-creature `Effect::Modify`,
/// static `AddProtection(Protection::Colors(..))`, and static `Modification::Grant` of an
/// activated ability, appended in `effect_openings` so earlier scenario numbers stay put.
pub(super) fn modification_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    while_source_openings(def, out);
    attacking_modify_openings(def, out);
    static_protection_openings(def, out);
    static_grant_openings(def, out);
    openings::extra_openings(def, out);
    duration::openings(def, out);
    shrink::openings(def, out);
}

/// Late static-layer openings (static conditions, negative-toughness Auras, token lords, and
/// Equipment static grants/keyword removals), appended at the end of `late_openings`.
pub(in crate::derive) fn static_layer_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    static_layers::openings(def, &mut out);
    out
}

fn has_while_source(ability: &Ability) -> bool {
    matches!(ability.body(), Behavior::Data(effect) if effect.any(&|e| {
        matches!(e, Effect::Modify { duration: Duration::WhileSource(_), .. })
    }))
}

/// After a `Duration::WhileSource(_)` modification applies, bounce the source with Boomerang
/// so the modification ends under `WhileSource` while an `Indefinite` mutant keeps it.
fn while_source_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::BOOMERANG {
        return;
    }
    let front_triggers = def.front().abilities.iter().any(|a| {
        matches!(a.kind(), AbilityKind::Spell | AbilityKind::Triggered)
            && a.trigger()
                .is_none_or(|t| matches!(t.event, TriggerEvent::Enters))
            && has_while_source(a)
    });
    if front_triggers {
        let mut opening = Opening::new(def, Place::Hand, "remove source after while-source modify");
        opening.permanent(P0, names::ISLAND);
        opening.permanent(P0, names::ISLAND);
        opening.permanent(P0, props::VANILLA.card);
        opening.admit(def, props::VANILLA.card);
        opening
            .stimuli
            .push(Stimulus::Try(Action::cast(P0, def.name)));
        opening.aim(P0, props::FLIER.card);
        opening.cast(def, P0, names::BOOMERANG);
        opening.aim(P0, def.name);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let source = source_name(def, place);
        for (i, ability) in def.face(ix).abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated || !has_while_source(ability) {
                continue;
            }
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            let mut opening = Opening::new(
                def,
                place,
                format!("activate {index} then remove source after while-source modify"),
            );
            opening.permanent(P0, names::ISLAND);
            opening.permanent(P0, names::ISLAND);
            opening.permanent(P0, props::VANILLA.card);
            opening.admit(def, props::VANILLA.card);
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, source, index)));
            opening.aim(P0, props::FLIER.card);
            opening.cast(def, P0, names::BOOMERANG);
            opening.aim(P0, source);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
}

fn modifies_attacking_untargeted(ability: &Ability) -> bool {
    if !ability.targets().is_empty() {
        return false;
    }
    let Behavior::Data(effect) = ability.body() else {
        return false;
    };
    effect.any(&|e| {
        if let Effect::Modify { objects, .. } = e {
            let (Objects::All { filter, .. }
            | Objects::InZoneOf { filter, .. }
            | Objects::Matching(_, filter)) = *objects
            else {
                return false;
            };
            let mut attacking = false;
            filter.walk(&mut |node| {
                if matches!(node, Node::Filter(Filter::Attacking)) {
                    attacking = true;
                }
            });
            return attacking;
        }
        false
    })
}

/// Activate or cast an untargeted `Effect::Modify` over attacking creatures during combat with
/// a high-toughness attacker that survives combat, so `past_temporary_modifications` can also
/// play it past cleanup.
fn attacking_modify_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::INDOMITABLE_ANCIENTS {
        return;
    }
    if def
        .front()
        .abilities
        .iter()
        .any(|a| a.kind() == AbilityKind::Spell && modifies_attacking_untargeted(a))
    {
        let mut opening = Opening::new(def, Place::Hand, "modify a surviving attacker");
        opening.permanent(P0, names::INDOMITABLE_ANCIENTS);
        opening.admit(def, names::INDOMITABLE_ANCIENTS);
        opening.stimuli.extend([
            Stimulus::PassUntil(TURN, TurnStep::DeclareAttackers),
            Stimulus::PassPriorityTo(P0),
            Stimulus::Try(Action::cast(P0, def.name)),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let source = source_name(def, place);
        for (i, ability) in def.face(ix).abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated || !modifies_attacking_untargeted(ability) {
                continue;
            }
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            let mut opening = Opening::new(
                def,
                place,
                format!("activate {index} to modify a surviving attacker"),
            );
            opening.permanent(P0, names::INDOMITABLE_ANCIENTS);
            opening.admit(def, names::INDOMITABLE_ANCIENTS);
            opening.stimuli.extend([
                Stimulus::PassUntil(TURN, TurnStep::DeclareAttackers),
                Stimulus::PassPriorityTo(P0),
                Stimulus::Try(Action::activate(P0, source, index)),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }
    }
}

/// Color-specific combat attacker, blocker and noncreature removal spell for protection checks.
pub(super) const PROTECTION_CASES: &[(Colors, &str, &str, &str, &str, &str, bool)] = &[
    (
        Colors::WHITE,
        "white",
        names::SAVANNAH_LIONS,
        props::VANILLA.card,
        names::REVOKE_EXISTENCE,
        props::ARTIFACT.card,
        false,
    ),
    (
        Colors::BLUE,
        "blue",
        names::WIND_DRAKE,
        props::FLIER.card,
        names::BOOMERANG,
        props::ARTIFACT.card,
        false,
    ),
    (
        Colors::BLACK,
        "black",
        names::GURMAG_ANGLER,
        props::VANILLA.card,
        names::SINKHOLE,
        names::ISLAND,
        false,
    ),
    (
        Colors::RED,
        "red",
        names::HILL_GIANT,
        props::VANILLA.card,
        names::SHATTER,
        props::ARTIFACT.card,
        false,
    ),
    (
        Colors::GREEN,
        "green",
        names::CRAW_WURM,
        props::VANILLA.card,
        names::NATURALIZE,
        props::ARTIFACT.card,
        true,
    ),
];

/// For a static ability granting protection from one or more colors:
/// 1) Have an affected creature of player 0's block a lethal attacker of that color so
///    dropping the protection kills the blocker (`StaticModification`).
/// 2) When the ability affects a filtered subset of battlefield permanents, target an
///    unaffected noncreature permanent with a spell of that color so broadening the filter
///    to `Filter::Any` makes the spell illegal (`StaticAffected`).
fn static_protection_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let mut colors = Colors::NONE;
    let mut filtered_battlefield = false;
    for ability in def.front().abilities {
        let Some(layer) = ability.layer() else {
            continue;
        };
        for modification in layer.modifications {
            if let Modification::AddProtection(Protection::ColorWords(words)) = *modification {
                colors = colors.union(words.read(&Words::NONE));
                if matches!(
                    layer.affected,
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter
                    } if !matches!(filter, Filter::Any)
                ) {
                    filtered_battlefield = true;
                }
            }
        }
    }
    if colors.is_empty() {
        return;
    }
    for &(color, name, attacker, blocker, spell, noncreature, needs_forest) in PROTECTION_CASES {
        if !colors.contains(color) {
            continue;
        }
        let mut block = Opening::new(
            def,
            Place::Battlefield(FaceIx::FRONT),
            format!("block a {name} attacker under protection"),
        );
        block.permanent(P0, blocker);
        block.admit(def, blocker);
        block.permanent(P1, attacker);
        block.admit(def, attacker);
        block.stimuli.extend([
            Stimulus::PassUntil(LAST_TURN, TurnStep::EndOfCombat),
            Stimulus::Keep,
        ]);
        out.push(block);
        if filtered_battlefield && def.name != spell {
            let mut target = Opening::new(
                def,
                Place::Battlefield(FaceIx::FRONT),
                format!("cast {name} removal on an unaffected permanent"),
            );
            if needs_forest {
                target.permanent(P0, names::FOREST);
            }
            target.cast(def, P0, spell);
            target.aim(P0, noncreature);
            target.stimuli.push(Stimulus::Keep);
            out.push(target);
        }
    }
}

/// Activate a non-mana activated ability granted by a static ability (on an Aura's enchanted
/// creature or on a creature of player 0's), so dropping the `Modification::Grant` fails.
fn static_grant_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let front = def.front();
    let mut attached_grant = false;
    let mut battlefield_grant = false;
    for ability in front.abilities {
        let Some(layer) = ability.layer() else {
            continue;
        };
        let grants_activated = layer.modifications.iter().any(|m| {
            matches!(m, Modification::Grant(ix)
                if front.grants.get(ix.index()).is_some_and(|g| g.kind() == AbilityKind::Activated))
        });
        if !grants_activated {
            continue;
        }
        match layer.affected {
            Objects::AttachedTo if front.types.contains(Types::ENCHANTMENT) => {
                attached_grant = true;
            }
            Objects::All {
                zone: Zone::Battlefield,
                ..
            } => battlefield_grant = true,
            _ => {}
        }
    }
    if attached_grant {
        let shrinks = front.grants.iter().any(|g| {
            g.kind() == AbilityKind::Activated
                && matches!(g.body(), Behavior::Data(e) if e.any(&|i| {
                    matches!(i, Effect::Modify { modifications, .. }
                        if modifications.iter().any(|m| matches!(m, Modification::ModifyPt(_, t) if *t < 0)))
                }))
        });
        let (wearer, other) = if shrinks {
            (props::GREEN_CREATURE.card, props::VANILLA.card)
        } else {
            (props::VANILLA.card, props::GREEN_CREATURE.card)
        };
        let mut opening = Opening::new(def, Place::Hand, "enchant own creature and activate grant");
        opening.permanent(P0, wearer);
        opening.admit(def, wearer);
        opening.permanent(P0, other);
        opening.admit(def, other);
        if shrinks && def.name != names::INDOMITABLE_ANCIENTS {
            opening.permanent(P1, names::INDOMITABLE_ANCIENTS);
            opening.admit(def, names::INDOMITABLE_ANCIENTS);
        }
        opening
            .stimuli
            .push(Stimulus::Try(Action::cast(P0, def.name)));
        opening.aim(P0, wearer);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate_granted(P0, wearer, 0)));
        if shrinks && def.name != names::INDOMITABLE_ANCIENTS {
            opening.aim(P0, names::INDOMITABLE_ANCIENTS);
        }
        opening.stimuli.push(Stimulus::Act(Action::assert(
            Assertion::ActivationAvailable {
                player: P0,
                card: other,
                available: false,
            },
        )));
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
    if battlefield_grant {
        let mut opening = Opening::new(
            def,
            Place::Battlefield(FaceIx::FRONT),
            "activate granted ability on own creature",
        );
        opening.permanent(P0, props::VANILLA.card);
        opening.admit(def, props::VANILLA.card);
        opening.stimuli.push(Stimulus::Try(Action::activate_granted(
            P0,
            props::VANILLA.card,
            0,
        )));
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}
