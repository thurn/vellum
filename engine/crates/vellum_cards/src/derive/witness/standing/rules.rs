//! Openings for rules about players and for what only a second card or a second spell shows: a
//! limit on draws, a smaller hand, a cheaper noncreature spell, max speed, a creature that
//! another player manifested, and a creature type chosen as the source enters.

use vellum_card::{
    Ability, AbilityKind, CardDef, ChosenKind, CounterKind, Designation, Effect, FaceDownWay,
    Filter, Governed, HandSize, ManaColor, Manifest, Node, Objects, PlayerRules, Players, Seat,
    SpellCost, Types, Zone,
};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent};
use vellum_scenario_types::ME;

use super::board;
use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::derive::recipe::{self, Opening};
use crate::derive::witness::trigger::cycle_cards;
use crate::{names, props};

pub(super) fn openings(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    let face = match place {
        Place::Battlefield(ix) => def.face(ix),
        Place::Hand => {
            type_chosen_as_it_enters(def, out);
            ward_of_a_manifested_creature(def, out);
            return;
        }
        _ => return,
    };
    for ability in face.abilities {
        if ability.kind() == AbilityKind::Static && ability.designation() == Designation::MaxSpeed {
            let mut opening = Opening::new(def, place, "at max speed");
            opening.start.setup.players[P0.index()].speed = 4;
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
        let Some(rule) = ability.rule() else { continue };
        match rule.what {
            Governed::Player(rules) if rules.contains(PlayerRules::ONE_DRAW_EACH_TURN) => {
                for player in [P0, P1] {
                    let label = format!("draw two cards in a turn of {player}");
                    let mut opening = Opening::new(def, place, label);
                    opening.own_turn(player);
                    cycle_cards(def, &mut opening, player, 2);
                    opening.stimuli.push(Stimulus::Keep);
                    out.push(opening);
                }
            }
            Governed::MaximumHandSize(HandSize::Plus(..=-7)) => {
                out.extend(beside_a_larger_hand(def, place));
            }
            Governed::SpellCosts {
                spells: Filter::Any,
                change: SpellCost::Less(n),
                ..
            } => out.extend(noncreature_spell(def, place, n)),
            Governed::PlayLands => {
                out.extend([P0, P1].map(|player| land_in_hand(def, place, player)));
            }
            Governed::ExtraLandPlays(extra) => out.extend(no_more_lands(def, place, extra)),
            _ => {}
        }
    }
    for (i, ability) in face.abilities.iter().enumerate() {
        if ability.kind() == AbilityKind::Mana && ability.condition().is_some() {
            out.extend(mana_not_offered(def, place, i));
        }
    }
}

/// "You can't play lands.": `player`, with no land on the battlefield, tries to play the one in
/// their hand. The artifact there keeps their priority a decision.
fn land_in_hand(def: &'static CardDef, place: Place, player: Seat) -> Opening {
    let mut opening = Opening::new(def, place, format!("a land in the hand of {player}"));
    opening.own_turn(player);
    board::retain(&mut opening, P0, |p| p.card == def.name);
    board::retain(&mut opening, P1, |p| p.card == def.name);
    opening.start.setup.players[player.index()].hand = &[names::FOREST, props::ARTIFACT.card];
    opening.stimuli.extend([
        Stimulus::Try(Action::PlayLand {
            player,
            card: names::FOREST,
        }),
        Stimulus::Try(Action::assert(Assertion::Decision {
            player,
            kind: DecisionKind::Priority,
            candidates: 2,
        })),
        Stimulus::Keep,
    ]);
    opening
}

/// "You may play an additional land on each of your turns", on a card with an activated ability
/// too: after two lands player 0 can only pass or cast an artifact, with a third land in hand.
/// Their lands make no mana that another ability of the source could use.
fn no_more_lands(def: &'static CardDef, place: Place, extra: u8) -> Option<Opening> {
    let activated = |a: &Ability| a.kind() == AbilityKind::Activated;
    let abilities = def.front().abilities;
    let cost = abilities.iter().find(|a| activated(a))?.cost().mana;
    let white = ManaColor::White.index();
    let needs_another_color =
        (cost.symbols.iter().enumerate()).any(|(color, &n)| color != white && n > 0);
    if !needs_another_color {
        return None;
    }
    let plays = usize::from(extra) + 1;
    let mut opening = Opening::new(def, place, format!("play {plays} lands and no more"));
    board::retain(&mut opening, P0, |p| p.card == def.name);
    let mut hand = vec![names::PLAINS; plays + 1];
    hand.push(props::ARTIFACT.card);
    opening.start.setup.players[P0.index()].hand = Vec::leak(hand);
    let play = Action::PlayLand {
        player: P0,
        card: names::PLAINS,
    };
    opening
        .stimuli
        .extend(std::iter::repeat_n(Stimulus::Try(play), plays));
    opening.stimuli.extend([
        Stimulus::Act(ME.deciding(DecisionKind::Priority, 2)),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// "{T}, Pay 1 life: Add one mana of any color. Activate only if you control an artifact": with
/// the source as player 0's one permanent, a spell of a color that only this ability makes
/// can't be cast.
fn mana_not_offered(def: &'static CardDef, place: Place, index: usize) -> Option<Opening> {
    let Place::Battlefield(ix) = place else {
        return None;
    };
    let abilities = def.face(ix).abilities;
    let makes = |ability: &Ability, color| {
        ability.kind() == AbilityKind::Mana && ability.produces().includes(color)
    };
    let (_, spell) = [
        (ManaColor::White, names::SAVANNAH_LIONS),
        (ManaColor::Red, names::MONSS_GOBLIN_RAIDERS),
    ]
    .into_iter()
    .find(|&(color, spell)| {
        let others = abilities.iter().enumerate().filter(|&(i, _)| i != index);
        def.name != spell
            && makes(&abilities[index], color)
            && !others.into_iter().any(|(_, other)| makes(other, color))
    })?;
    let mut opening = Opening::new(def, place, format!("mana ability {index} not offered"));
    board::retain(&mut opening, P0, |p| p.card == def.name);
    opening.hand(P0, spell);
    opening.admit(def, spell);
    opening.stimuli.extend([
        Stimulus::Act(Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: spell,
            available: false,
        })),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// "Each opponent's maximum hand size is reduced by seven": seven and eight fewer than seven
/// are both no cards. An opponent whose own permanent gives them one more keeps one card or
/// none.
fn beside_a_larger_hand(def: &'static CardDef, place: Place) -> Option<Opening> {
    let larger = names::MINAMO_SCROLLKEEPER;
    if def.name == larger {
        return None;
    }
    let mut opening = Opening::new(def, place, "discard with a larger maximum hand size");
    let turn = opening.start.setup.turn;
    opening.start = opening.start.at(turn, P1, TurnStep::End);
    opening.start.setup.players[P1.index()].hand = &[names::ISLAND; 3];
    board::add(&mut opening, def, P1, Permanent::new(larger));
    opening.stimuli.extend([
        Stimulus::PassUntil(turn + 1, TurnStep::Upkeep),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// "Spells you cast cost {1} less": player 0 casts one that is not a creature spell.
fn noncreature_spell(def: &'static CardDef, place: Place, less: u8) -> Option<Opening> {
    let noncreature = board::not(Filter::Types(Types::CREATURE));
    let generic = less.saturating_add(1);
    let card = recipe::cost_partner(def, P0, noncreature, generic)?;
    let mut opening = Opening::new(def, place, "cast a noncreature spell");
    recipe::add_lands_for(&mut opening, P0, card, 1);
    opening.cast(def, P0, card);
    opening.stimuli.push(Stimulus::Hold);
    Some(opening)
}

/// "As this enters, choose a creature type. Creatures of the chosen type get -1/-1": the first
/// type the walk names is that of a creature with counters, which survives with a power and
/// toughness that show the change.
fn type_chosen_as_it_enters(def: &'static CardDef, out: &mut Vec<Opening>) {
    let reads_type = def.front().abilities.iter().any(|ability| {
        let Some(layer) = ability.layer() else {
            return false;
        };
        let mut found = false;
        if let Objects::All { filter, .. } = layer.affected {
            filter.walk(&mut |node| {
                found |= matches!(node, Node::Filter(Filter::Chosen(ChosenKind::CreatureType)));
            });
        }
        found
    });
    if !reads_type {
        return;
    }
    let mut opening = Opening::new(def, Place::Hand, "choose the type of a large creature");
    let large = Permanent::new(props::VANILLA.card).counters(CounterKind::PlusOne, 4);
    board::add(&mut opening, def, P0, large);
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// "Its controller manifests the top card of their library": player 0 casts the spell on the
/// opponent's creature and then Lightning Bolt with their last land. A cloaked creature would
/// have ward {2}, which player 0 can't pay (CR 701.58a).
fn ward_of_a_manifested_creature(def: &'static CardDef, out: &mut Vec<Opening>) {
    let manifests = def.front().abilities.iter().any(|ability| {
        ability.kind() == AbilityKind::Spell
            && ability.data_effects().any(|effect| {
                effect.any(&|e| {
                matches!(e, Effect::Manifest(Manifest { way: FaceDownWay::Manifest, player, .. })
                        if *player != Players::You)
            })
            })
    });
    if !manifests || def.name == names::LIGHTNING_BOLT {
        return;
    }
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "bolt the creature another player manifested",
    );
    let cost = def.front().cost;
    opening.start.setup.players[P0.index()].permanents = &[];
    recipe::add_lands_for(&mut opening, P0, def.name, 1);
    for _ in 0..cost.generic {
        opening.permanent(P0, names::ISLAND);
    }
    opening.permanent(P0, names::MOUNTAIN);
    // A name that nothing else in the position has, so that Lightning Bolt can name it.
    opening.start = opening
        .start
        .library(P1, &[props::GREEN_CREATURE.card, names::ISLAND]);
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    opening.aim(P0, props::FLIER.card);
    opening.cast(def, P0, names::LIGHTNING_BOLT);
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}
