//! Combats with blocks in them, for a card that asks which creatures are in a block with a
//! creature ([`Filter::InCombatWith`]). Beside the card's own block there is another one, so that
//! a definition that asked for any blocking creature, or for the other side of the block, would
//! take the wrong ones.
//!
//! Neither oracle's exporter can say which of several attackers a creature blocks, so the other
//! block is in the air: the card's opponent there has no flying, and the creature beside the card
//! meets one that can block only creatures with flying, or is one.

use vellum_card::{
    Ability, AbilityKind, CardDef, CostPart, Effect, Filter, Keywords, Node, Objects, Zone,
};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Permanent};
use vellum_scenario_types::{ME, Pick, THEM};

use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN, partners};
use crate::derive::recipe::{Opening, matches, source_name};
use crate::{CARDS, names, props};

/// The creature in the card's own block: a 2/10, so that it outlives the damage.
const FACING: &str = names::INDOMITABLE_ANCIENTS;
/// The attacker of the other block, a 2/2 with flying.
const ATTACKER: &str = names::WIND_DRAKE;
/// The blocker of the other block, a 2/3 that can block only creatures with flying.
const BLOCKER: &str = names::CLOUD_ELEMENTAL;
/// Regenerates target permanent for {1}{G/W}.
const SHIELD: &str = names::REKNIT;

/// What happens once blockers are declared.
#[derive(Clone, Copy)]
enum During {
    Nothing,
    /// The card's activated ability with this number.
    Activate(u8),
    /// The card itself, an instant.
    Cast,
}

pub(super) fn openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    out.extend(after_targeted_block(def));
    if [FACING, ATTACKER, BLOCKER, SHIELD].contains(&def.name) || !asks(def) {
        return;
    }
    let destroys = (def.faces.iter().flat_map(|face| face.abilities)).any(|ability| {
        super::effects::has_effect(ability, &|e| matches!(e, Effect::Destroy { .. }))
    });
    let shields: &[bool] = if destroys { &[false, true] } else { &[false] };
    for place in Place::of(def) {
        let mut plays = vec![During::Nothing];
        let mut taps = Vec::new();
        match place {
            Place::Battlefield(face) => {
                for (i, ability) in def.face(face).abilities.iter().enumerate() {
                    let Ok(index) = u8::try_from(i) else {
                        continue;
                    };
                    if activates(ability) {
                        plays.push(During::Activate(index));
                    }
                    if ability.cost().parts().contains(&CostPart::TAP) {
                        taps.push(index);
                    }
                }
                out.push(several_blockers(def, place));
            }
            Place::Hand if def.front().abilities.iter().any(is_spell) => {
                plays = vec![During::Cast];
            }
            _ => continue,
        }
        for attacks in [true, false] {
            for &during in &plays {
                // An attacker is tapped, and can't pay {T}.
                if attacks && matches!(during, During::Activate(i) if taps.contains(&i)) {
                    continue;
                }
                for &shielded in shields {
                    out.push(two_blocks(def, place, attacks, during, shielded));
                }
            }
        }
    }
}

/// Have the target blocker block a creature before casting. A linked target needs the
/// declaration itself, and an effect that reads earlier blocks can exercise that history
/// after combat has ended.
fn after_targeted_block(def: &'static CardDef) -> Option<Opening> {
    let spell = def.front().spell_ability()?;
    let targets = spell.targets();
    let linked = targets.iter().find_map(|spec| {
        spec.blocked_this_turn_by_target
            .map(|index| (usize::from(index), spec.filter))
    });
    let (blocker_index, attacker_filter, step) = if let Some((index, filter)) = linked {
        (index, filter, TurnStep::DeclareBlockers)
    } else {
        if targets.is_empty() {
            return None;
        }
        let mut index = None;
        spell.walk(&mut |node| {
            if let Node::Objects(Objects::BlockedThisTurnBy(Objects::Target(target))) = node {
                index = Some(target.index());
            }
        });
        (index?, Filter::Any, TurnStep::PostcombatMain)
    };
    let blocker_filter = targets.get(blocker_index)?.filter;
    // Prefer a blocker that survives combat without killing the attacker.
    let blocker = CARDS
        .get(names::WALL_OF_STONE)
        .filter(|card| matches(blocker_filter, card, P1, Zone::Battlefield))
        .map(|card| Permanent::new(card.name))
        .or_else(|| partners::blocker(def, P1, blocker_filter))?;
    // An ordinary ground attacker can be blocked by a Wall without reach.
    let attacker = CARDS
        .get(props::GREEN_CREATURE.card)
        .filter(|card| matches(attacker_filter, card, P0, Zone::Battlefield))
        .map(|card| Permanent::new(card.name))
        .or_else(|| partners::attacker(def, P0, attacker_filter, &|name| name == blocker.card))?;
    let mut opening = Opening::new(def, Place::Hand, "cast after the target blocks");
    let mine = opening.start.setup.players[P0.index()].permanents;
    opening.start = opening
        .start
        .at(TURN, P0, TurnStep::BeginningOfCombat)
        .permanents(P0, Vec::leak([mine, &[attacker]].concat()))
        .permanents(P1, Vec::leak(vec![blocker]));
    opening.admit(def, attacker.card);
    opening.admit(def, blocker.card);
    opening.stimuli.extend([
        Stimulus::Act(ME.attacks_with(attacker.card)),
        Stimulus::Act(ME.done_attacking()),
        Stimulus::Act(THEM.chooses(DecisionKind::Blocker, blocker.card)),
        Stimulus::Act(THEM.answers(DecisionKind::Blocker, Pick::Done)),
        Stimulus::PassUntil(TURN, step),
        Stimulus::Try(Action::cast(P0, def.name)),
    ]);
    Some(opening)
}

/// Whether a part of `def` asks which creatures are in a block with one.
fn asks(def: &CardDef) -> bool {
    let mut found = false;
    def.walk(&mut |node| found |= matches!(node, Node::Filter(Filter::InCombatWith(..))));
    found
}

/// Whether an ability of `def` asks for a creature with flying that is in a block.
fn asks_of_fliers(def: &CardDef) -> bool {
    let flying = |filter: &Filter| {
        let mut found = false;
        filter.walk(&mut |node| {
            found |= matches!(node, Node::Filter(Filter::Keywords(k)) if k.contains(Keywords::FLYING));
        });
        found
    };
    let mut targets = def.front().abilities.iter().flat_map(Ability::targets);
    targets.any(|spec| spec.filter.reads_block() && flying(&spec.filter))
}

fn activates(ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Activated && ability.zones().contains(Zone::Battlefield)
}

fn is_spell(ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Spell
}

/// The card attacks alone into three creatures, and the runs have one or more of them block. The
/// run stops as blockers have been declared, where a count of them shows.
fn several_blockers(def: &'static CardDef, place: Place) -> Opening {
    let mut opening = Opening::new(def, place, "attack into several blockers");
    opening.start = opening.start.at(TURN, P0, TurnStep::BeginningOfCombat);
    let blockers = [
        FACING,
        props::GREEN_CREATURE.card,
        props::GREEN_WHITE_CREATURE.card,
    ];
    opening.start.setup.players[P1.index()].permanents =
        Vec::leak(blockers.map(Permanent::new).to_vec());
    for card in blockers {
        opening.admit(def, card);
    }
    opening.stimuli.extend([
        Stimulus::Act(ME.attacks_with(source_name(def, place))),
        Stimulus::Act(ME.done_attacking()),
        Stimulus::PassUntil(TURN, TurnStep::DeclareBlockers),
        Stimulus::Keep,
    ]);
    opening
}

/// The card, or for an instant a creature of its player's, is in a block with [`FACING`] beside
/// the block of [`ATTACKER`] and [`BLOCKER`]. It attacks, or blocks on the opponent's
/// turn before. With
/// `shielded`, its player first gives [`FACING`] a regeneration shield.
fn two_blocks(
    def: &'static CardDef,
    place: Place,
    attacks: bool,
    during: During,
    shielded: bool,
) -> Opening {
    let label = format!(
        "{} beside another block{}{}",
        if attacks { "attack" } else { "block" },
        if shielded {
            " with a regeneration shield"
        } else {
            ""
        },
        match during {
            During::Nothing => String::new(),
            During::Activate(i) => format!(" and use ability {i}"),
            During::Cast => " and cast it".to_owned(),
        },
    );
    let mut opening = Opening::new(def, place, label);
    let mine = if let Place::Battlefield(_) = place {
        source_name(def, place)
    } else {
        opening.permanent(P0, props::GREEN_CREATURE.card);
        opening.admit(def, props::GREEN_CREATURE.card);
        props::GREEN_CREATURE.card
    };
    let (turn, seat, attacker, blocker) = if attacks {
        (TURN, P0, ME, THEM)
    } else {
        (TURN - 1, P1, THEM, ME)
    };
    opening.start = opening.start.at(turn, seat, TurnStep::BeginningOfCombat);
    let (beside, facing) = if attacks {
        (ATTACKER, [FACING, BLOCKER])
    } else {
        (BLOCKER, [FACING, ATTACKER])
    };
    opening.permanent(P0, beside);
    opening.start.setup.players[P1.index()].permanents =
        Vec::leak(facing.map(Permanent::new).to_vec());
    for card in [FACING, ATTACKER, BLOCKER] {
        opening.admit(def, card);
    }
    let blocks: &[(&'static str, &'static str)] = if attacks {
        &[(mine, FACING), (ATTACKER, BLOCKER)]
    } else if asks_of_fliers(def) {
        // The card's own block is the one in the air: "target creature with flying blocked by
        // this creature".
        &[(ATTACKER, mine)]
    } else {
        &[(FACING, mine), (ATTACKER, BLOCKER)]
    };
    let act = Stimulus::Act;
    (opening.stimuli).extend(
        blocks
            .iter()
            .map(|&(card, _)| act(attacker.attacks_with(card))),
    );
    opening.stimuli.push(act(attacker.done_attacking()));
    (opening.stimuli).extend(
        (blocks.iter()).map(|&(_, card)| act(blocker.chooses(DecisionKind::Blocker, card))),
    );
    opening.stimuli.extend([
        act(blocker.answers(DecisionKind::Blocker, Pick::Done)),
        Stimulus::PassUntil(turn, TurnStep::DeclareBlockers),
        Stimulus::PassPriorityTo(P0),
    ]);
    if shielded {
        for _ in 0..2 {
            opening.permanent(P0, names::FOREST);
        }
        opening.cast(def, P0, SHIELD);
        opening.aim(P0, FACING);
    }
    match during {
        During::Nothing => {}
        During::Activate(i) => {
            let source = source_name(def, place);
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, source, i)));
        }
        During::Cast => opening
            .stimuli
            .push(Stimulus::Try(Action::cast(P0, def.name))),
    }
    opening.stimuli.extend([
        Stimulus::PassUntil(turn, TurnStep::PostcombatMain),
        Stimulus::Keep,
    ]);
    opening
}

/// For a trigger that compares the powers of the two creatures of a block: a 3/3 and a 2/2
/// each attack into blockers of equal and of the other power, so one block has a lesser blocker
/// and one a greater blocker, each beside an equal one.
pub(in crate::derive) fn power_blocks(def: &'static CardDef, place: Place) -> [Opening; 2] {
    [
        (names::HILL_GIANT, "a 3/3 attacks into a 3/3 and a 2/2"),
        (names::GRIZZLY_BEARS, "a 2/2 attacks into a 3/3 and a 2/2"),
    ]
    .map(|(attacker, label)| {
        let mut opening = Opening::new(def, place, label);
        opening.permanent(P0, attacker);
        opening.permanent(P1, names::HILL_GIANT);
        opening.permanent(P1, names::GRIZZLY_BEARS);
        opening.stimuli.extend([
            Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
            Stimulus::Keep,
        ]);
        opening
    })
}
