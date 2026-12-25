//! Openings for static abilities about attacking or face-down creatures, and for protection from
//! a class of source given to another permanent. Nothing about these shows in the main phase of a
//! position where no creature attacks or is face down. The generator plays these after every
//! other opening of the card, so the numbers of the scenarios before them stay the same.

use vellum_card::{
    Ability, Behavior, CardDef, Effect, FaceIx, Filter, Modification, Node, Objects, Players,
    Protection, SourceClass, Types,
};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, P0, P1, Permanent};

use super::standing::only_untapped_blocker;
use crate::derive::play::{Stimulus, direct_action};
use crate::derive::position::{LAST_TURN, Place, TURN};
use crate::derive::recipe::Opening;
use crate::{CARDS, names, props};

pub(in crate::derive) fn openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let affects = |wanted: Filter| {
            (def.face(ix).abilities.iter())
                .filter_map(Ability::layer)
                .any(|layer| affected_mentions(layer.affected, wanted))
        };
        if affects(Filter::Attacking) || affects(Filter::AttackingPlayer(&Players::EachOpponent)) {
            attacks(def, place, &mut out);
            if affects(Filter::Token) && !def.tokens.is_empty() {
                out.push(own_tokens_attack(def));
            }
        }
        if affects(Filter::FaceDown) {
            out.push(beside_face_down(def, place));
        }
    }
    for (i, ability) in def.front().abilities.iter().enumerate() {
        if let Some(class) = class_given(ability) {
            protected_attacker(def, i, class, &mut out);
        }
    }
    out
}

/// Whether the filter of what a static ability affects has a part `wanted`.
fn affected_mentions(affected: Objects, wanted: Filter) -> bool {
    let (Objects::All { filter, .. } | Objects::Other(&Objects::All { filter, .. })) = affected
    else {
        return false;
    };
    let mut found = false;
    filter.walk(&mut |node| found |= matches!(node, Node::Filter(part) if *part == wanted));
    found
}

/// Creatures of each player's attack in turn. One run stops once blockers are declared, while
/// the attackers are still attacking and their power and toughness show, and one goes on past
/// combat damage, which shows a keyword such as double strike or lifelink.
fn attacks(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    for (player, turn, whose) in [(P0, TURN, "your"), (P1, LAST_TURN, "the opponent's")] {
        for (step, until) in [
            (TurnStep::DeclareBlockers, "hold"),
            (TurnStep::EndOfCombat, "finish"),
        ] {
            let mut opening = Opening::new(def, place, format!("{until} {whose} attack"));
            opening.permanent(player, props::GREEN_CREATURE.card);
            opening
                .stimuli
                .extend([Stimulus::PassUntil(turn, step), Stimulus::Keep]);
            out.push(opening);
        }
    }
}

/// The source enters and creates its tokens, which attack in its controller's next turn.
fn own_tokens_attack(def: &'static CardDef) -> Opening {
    let mut opening = Opening::new(def, Place::Hand, "attack with the tokens it created");
    opening.stimuli.extend([
        Stimulus::Try(Action::cast(P0, def.name)),
        Stimulus::PassUntil(TURN + 2, TurnStep::EndOfCombat),
        Stimulus::Keep,
    ]);
    opening
}

/// The source's controller casts two creatures face down and turns one of them face up, so that
/// the position ends with one of each. The oracles' exporters can't start a position with a
/// face-down creature.
fn beside_face_down(def: &'static CardDef, place: Place) -> Opening {
    let (hidden, shown) = (names::BRANCHSNAP_LORIAN, names::SCORNFUL_EGOTIST);
    let mut opening = Opening::new(def, place, "turn one of two face-down creatures up");
    for card in [hidden, shown] {
        opening.hand(P0, card);
        opening.admit(def, card);
        opening
            .stimuli
            .push(Stimulus::Try(Action::cast_face(P0, card, FaceIx::DOWN)));
    }
    opening.stimuli.extend([
        Stimulus::Try(Action::TurnFaceUp {
            player: P0,
            card: shown,
        }),
        Stimulus::Keep,
    ]);
    opening
}

/// The class of source an ability gives a permanent other than its own protection from: an
/// Aura's static ability, or an effect of a spell or activated ability on its target.
fn class_given(ability: &Ability) -> Option<SourceClass> {
    let class = |modifications: &[Modification]| {
        modifications.iter().find_map(|m| match *m {
            Modification::AddProtection(Protection::From(class)) => Some(class),
            _ => None,
        })
    };
    if let Some(layer) = ability.layer() {
        return matches!(layer.affected, Objects::AttachedTo)
            .then(|| class(layer.modifications))
            .flatten();
    }
    let Behavior::Data(effect) = ability.body() else {
        return None;
    };
    let found = std::cell::Cell::new(None);
    effect.any(&|e| {
        if let Effect::Modify { modifications, .. } = e {
            found.set(found.get().or_else(|| class(modifications)));
        }
        false
    });
    found.get()
}

/// Player 0 gives a creature the protection, and it attacks beside one without it into the
/// opponent's only creature, which is in the class and can block only the other. For an effect
/// that ends, the game also goes on to the opponent's turn, where that creature attacks and
/// deals its damage to the one that had protection.
fn protected_attacker(
    def: &'static CardDef,
    index: usize,
    class: SourceClass,
    out: &mut Vec<Opening>,
) {
    let Some(rival) = member(def, class) else {
        return;
    };
    let is_static = def.front().abilities[index].layer().is_some();
    let (place, action) = if is_static {
        (Place::Hand, Action::cast(P0, def.name))
    } else if let Some(direct) = direct_action(def, index) {
        direct
    } else {
        return;
    };
    let mut give = |label: &str, second: bool, turn: u16| {
        let mut opening = Opening::new(def, place, label);
        opening.permanent(P0, props::VANILLA.card);
        if second {
            opening.permanent(P0, props::GREEN_WHITE_CREATURE.card);
        }
        only_untapped_blocker(def, &mut opening, Permanent::new(rival));
        opening.stimuli.push(Stimulus::Try(action));
        opening.aim(P0, props::VANILLA.card);
        opening.stimuli.extend([
            Stimulus::PassUntil(turn, TurnStep::EndOfCombat),
            Stimulus::Keep,
        ]);
        out.push(opening);
    };
    give("attack with a protected creature", false, TURN);
    give("attack with a protected creature and another", true, TURN);
    if !is_static {
        give("face an attack after protection ended", false, LAST_TURN);
    }
}

/// A creature in `class` with power and no abilities. No creature is an instant, a sorcery or a
/// spell.
fn member(def: &CardDef, class: SourceClass) -> Option<&'static str> {
    let types = match class {
        SourceClass::Creatures | SourceClass::Everything => {
            return Some(props::GREEN_CREATURE.card);
        }
        SourceClass::Artifacts => Types::ARTIFACT,
        SourceClass::Instants
        | SourceClass::Sorceries
        | SourceClass::ColoredSpells
        | SourceClass::Spells
        | SourceClass::PermanentsCastThisTurn
        | SourceClass::Subtype(_) => {
            return None;
        }
    };
    (CARDS.cards().iter().chain(CARDS.from_store()))
        .filter(|card| {
            let face = card.front();
            card.name != def.name
                && card.faces.len() == 1
                && face.types.contains(types.union(Types::CREATURE))
                && face.abilities.is_empty()
                && face.keywords == vellum_card::Keywords::NONE
                && face.power.is_some_and(|power| (1..=3).contains(&power))
        })
        .min_by_key(|card| (card.front().cost.mana_value(), card.name))
        .map(|card| card.name)
}
