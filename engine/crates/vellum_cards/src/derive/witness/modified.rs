//! Witnesses for "modified" (CR 700.9), its parts and "multicolored" (CR 105.2b): a creature
//! with a +1/+1 counter, an equipped creature, an opponent's creature enchanted by player 0's
//! Aura, and a two-color creature beside a one-color one. A mutant that reads "equipped" for
//! "modified" differs on the creature with a counter, one that reads "with a counter" differs on
//! the equipped one, and one that reads "colored" for "multicolored" differs on the one-color
//! creature.

use vellum_card::{CounterKind, Effect, Filter, Modification, Node};
use vellum_engine::card::CardDef;
use vellum_scenario::Permanent;
use vellum_scenario_types::{ME, Resolve};

use super::Witness;
use crate::{names, props};

/// A creature with a +1/+1 counter on it for each player: modified, and not equipped. Player
/// 1's is left out of "modified creatures you control". The two have different names, so a
/// script can target either.
const COUNTER_ON_CREATURE: Witness = Witness {
    words: "with a +1/+1 counter on a creature",
    mine: &[Permanent::new(props::GREEN_CREATURE.card).counters(CounterKind::PlusOne, 1)],
    theirs: &[Permanent::new(props::VANILLA.card).counters(CounterKind::PlusOne, 1)],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Player 0's creature equipped with Leonin Scimitar, which player 0 equips for {1} before the
/// opening: modified, and with no counter on it.
const EQUIPPED_CREATURE: Witness = Witness {
    words: "with an equipped creature",
    mine: &[
        Permanent::new(names::PLAINS),
        Permanent::new(props::EQUIPMENT.card),
        Permanent::new(props::VANILLA.card),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[
        ME.activates(props::EQUIPMENT.card, 1),
        ME.targets(props::VANILLA.card),
        Resolve,
    ],
};

/// Player 0's creature equipped with Shadowspear, a legendary Equipment, which player 0 equips for
/// {2} before the opening: what "with a legendary Equipment attached to it" asks for, and
/// [`EQUIPPED_CREATURE`] lacks.
const LEGENDARY_EQUIPMENT: Witness = Witness {
    words: "with a creature a legendary Equipment is attached to",
    mine: &[
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::SHADOWSPEAR),
        Permanent::new(props::VANILLA.card),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[
        ME.activates(names::SHADOWSPEAR, 2),
        ME.targets(props::VANILLA.card),
        Resolve,
    ],
};

/// Player 1's creature enchanted by player 0's Holy Strength: enchanted, and not modified, since
/// the Aura's controller is not the creature's (CR 700.9).
const OPPONENTS_AURA: Witness = Witness {
    words: "with an opponent's Aura on a creature",
    mine: &[Permanent::new(names::PLAINS)],
    theirs: &[Permanent::new(props::THIEF.card)],
    hand: &[names::HOLY_STRENGTH],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[
        ME.casts(names::HOLY_STRENGTH),
        ME.targets(props::THIEF.card),
        Resolve,
    ],
};

/// Player 0's green and white creature beside a green one: one multicolored, one only colored.
/// Player 1 has a two-color creature too, which "multicolored creatures you control" leaves
/// out. It has another name, so a script can target either.
const TWO_COLORS_AND_ONE: Witness = Witness {
    words: "with a two-color creature and a one-color creature",
    mine: &[
        Permanent::new(props::GREEN_WHITE_CREATURE.card),
        Permanent::new(props::GREEN_CREATURE.card),
    ],
    theirs: &[Permanent::new(names::JHESSIAN_INFILTRATOR)],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// The witnesses for the modification and color-count filters `def` names.
pub(super) fn modified_witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let (mut modified, mut equipped, mut enchanted, mut multicolored) =
        (false, false, false, false);
    let (mut legendary_equipment, mut other_aura) = (false, false);
    def.walk(&mut |node| match node {
        Node::Filter(Filter::Modified) => modified = true,
        Node::Filter(Filter::Equipped) => equipped = true,
        Node::Filter(Filter::EquippedWith(_)) => legendary_equipment = true,
        Node::Filter(Filter::Enchanted { .. } | Filter::EnchantedByYou) => enchanted = true,
        Node::Filter(Filter::EnchantedByAnother) => other_aura = true,
        Node::Filter(Filter::Multicolored) => multicolored = true,
        _ => {}
    });
    let mut found = Vec::new();
    if modified || equipped || enchanted {
        found.extend([&COUNTER_ON_CREATURE, &EQUIPPED_CREATURE]);
    }
    // Only an Aura its controller controls makes a permanent modified.
    if modified || enchanted || other_aura {
        found.push(&OPPONENTS_AURA);
    }
    if legendary_equipment {
        found.extend([&EQUIPPED_CREATURE, &LEGENDARY_EQUIPMENT]);
    }
    if multicolored {
        found.push(&TWO_COLORS_AND_ONE);
    }
    found
}

/// Player 0's creature with a +1/+1 counter beside player 1's 5/5 Gurmag Angler, so an
/// intervening-if "if you control a creature with a +1/+1 counter on it" fires and any
/// negative-toughness modification it applies to opponents' creatures leaves a surviving
/// creature to show both the P/T delta and its duration.
const COUNTER_AND_LARGE_CREATURE: Witness = Witness {
    words: "with a +1/+1 counter on your creature and a large opponent creature",
    mine: &[Permanent::new(props::VANILLA.card).counters(CounterKind::PlusOne, 1)],
    theirs: &[Permanent::new(names::GURMAG_ANGLER)],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Late counter-filter witnesses appended in `followed` so earlier scenario numbers stay put.
pub(super) fn late_modified_witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let (mut already, mut has_plus_one) = (false, false);
    def.walk(&mut |node| match node {
        Node::Filter(
            Filter::Modified | Filter::Equipped | Filter::Enchanted { .. } | Filter::EnchantedByYou,
        ) => {
            already = true;
        }
        Node::Filter(Filter::WithCounter(Some(CounterKind::PlusOne))) => has_plus_one = true,
        _ => {}
    });
    if already || !has_plus_one {
        return Vec::new();
    }
    let shrinks = def
        .faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .flat_map(vellum_card::Ability::data_effects)
        .any(|effect| {
            effect.any(&|e| {
                matches!(e, Effect::Modify { modifications, .. }
                    if modifications.iter().any(|m| matches!(m, Modification::ModifyPt(_, t) if *t < 0)))
            })
        });
    if shrinks {
        vec![&COUNTER_AND_LARGE_CREATURE]
    } else {
        vec![&COUNTER_ON_CREATURE]
    }
}
