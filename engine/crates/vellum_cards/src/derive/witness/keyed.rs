//! Witnesses for the ways to cast a card that a keyword of the `CostKeyword` table names: the
//! positions under which a keyed way is offered, so that its cost and condition are seen. Also
//! squad's, a cost paid any number of times, with the mana for two payments, and conspire's,
//! with creatures that share a color with the spell.

use vellum_card::CounterKind;
use vellum_engine::Zone;
use vellum_engine::card::{
    CardDef, CastingOption, Colors, CostAction, CostKeyword, CostPart, ReducingKeyword,
};
use vellum_scenario::Permanent;
use vellum_scenario::prelude::{ME, Resolve};

use super::{DAMAGED_OPPONENT, Witness};
use crate::{names, props};

/// Web-slinging with a tapped creature of player 0's to return to hand
/// (CR 702.188a): with none, the way is not offered.
const TAPPED_CREATURE: Witness = Witness {
    words: "with a tapped creature",
    mine: &[Permanent::new(props::VANILLA.card).tapped()],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Beam me up with an untapped creature of player 0's to return to hand (CR 702.196a): with
/// none, the card is not cast from the graveyard.
const CREATURE_TO_RETURN: Witness = Witness {
    words: "with a creature to return",
    mine: &[Permanent::new(props::VANILLA.card)],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Jump-start with a card in player 0's hand to discard (CR 702.133a): with none, the card is
/// not cast from the graveyard.
const CARD_TO_DISCARD: Witness = Witness {
    words: "with a card to discard",
    mine: &[],
    theirs: &[],
    hand: &[names::ISLAND],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Mayhem with the card discarded this turn (CR 702.187b): One with Nothing discards player 0's
/// hand, so the card, dealt to that hand, is in the graveyard as the opening begins. A card
/// that starts in the graveyard was not discarded, so its own scenarios never cast it.
const HAND_DISCARDED: Witness = Witness {
    words: "after discarding the hand",
    mine: &[Permanent::new(names::SWAMP)],
    theirs: &[],
    hand: &[names::ONE_WITH_NOTHING],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[ME.casts(names::ONE_WITH_NOTHING), Resolve],
};

/// Counters to remove from two creatures of player 0's for a spell that costs less for each: more
/// than one from one of them, so that which gives the next is a choice.
const COUNTERS_TO_REMOVE: Witness = Witness {
    words: "with +1/+1 counters to remove",
    mine: &[
        Permanent::new(props::VANILLA.card).counters(CounterKind::PlusOne, 2),
        Permanent::new(names::ISLAND),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Squad with two of each basic land of player 0's on top of what the opening pays the spell
/// with, so that the count step offers zero, one and two payments of any squad cost of two
/// mana symbols (CR 702.157a). With no mana to spare, the count is never asked.
const SQUAD_MANA: Witness = Witness {
    words: "with mana for two squad payments",
    mine: &[
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::ISLAND),
        Permanent::new(names::ISLAND),
        Permanent::new(names::SWAMP),
        Permanent::new(names::SWAMP),
        Permanent::new(names::MOUNTAIN),
        Permanent::new(names::MOUNTAIN),
        Permanent::new(names::FOREST),
        Permanent::new(names::FOREST),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Nonmana squad that exiles cards from player 0's graveyard (CR 702.157a): eight cards pay up
/// to two groups of four.
const SQUAD_GRAVEYARD: Witness = Witness {
    words: "with eight cards in graveyard for squad",
    mine: &[],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[names::SWAMP; 8],
    mine_library: &[],
    prelude: &[],
};

/// Nonmana squad that discards cards from player 0's hand alongside mana (CR 702.157a): two
/// cards in hand and spare mana pay up to two squad payments.
const SQUAD_DISCARD: Witness = Witness {
    words: "with cards to discard for squad",
    mine: &[
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::ISLAND),
        Permanent::new(names::ISLAND),
        Permanent::new(names::SWAMP),
        Permanent::new(names::SWAMP),
        Permanent::new(names::MOUNTAIN),
        Permanent::new(names::MOUNTAIN),
        Permanent::new(names::FOREST),
        Permanent::new(names::FOREST),
    ],
    theirs: &[],
    hand: &[names::ISLAND, names::MOUNTAIN],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Harmonize with an untapped 3-power creature of player 0's to tap (CR 702.180a): its power
/// reduces the cost, which with none may not be payable.
const CREATURE_TO_TAP: Witness = Witness {
    words: "with a 3-power creature to tap",
    mine: &[Permanent::new(props::FLIER.card)],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// A replicate cost that taps a permanent, with two creatures of every type to tap (CR 702.56a),
/// whatever quality the card asks for: they pay up to two times.
const REPLICATE_TAPS: Witness = Witness {
    words: "with two changelings to tap",
    mine: &[Permanent::new(names::GHOSTLY_CHANGELING); 2],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Offering with a creature of every type to sacrifice (CR 702.48a), whatever quality the card
/// asks for. Its mana cost reduces the spell's.
const CREATURE_TO_OFFER: Witness = Witness {
    words: "with a changeling to sacrifice",
    mine: &[Permanent::new(names::GHOSTLY_CHANGELING)],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// The paying witness for conspire (CR 702.78a) uses two creatures that share the spell's
/// color. They have distinct names so a script can pick either one even when targeting one
/// makes it distinguishable from the other. The other witness pairs one matching creature
/// with a colorless creature, so the cost is unavailable there.
macro_rules! conspire_pair {
    ($two:ident, $one:ident, $first:expr, $second:expr, $color:literal) => {
        const $two: Witness = Witness {
            words: concat!("with two ", $color, " creatures to tap"),
            mine: &[Permanent::new($first), Permanent::new($second)],
            theirs: &[],
            hand: &[],
            theirs_graveyard: &[],
            mine_graveyard: &[],
            mine_library: &[],
            prelude: &[],
        };
        const $one: Witness = Witness {
            words: concat!("with one ", $color, " creature and a colorless one to tap"),
            mine: &[
                Permanent::new($first),
                Permanent::new(props::COLORLESS_CREATURE.card),
            ],
            theirs: &[],
            hand: &[],
            theirs_graveyard: &[],
            mine_graveyard: &[],
            mine_library: &[],
            prelude: &[],
        };
    };
}

conspire_pair!(
    TWO_WHITE,
    ONE_WHITE,
    props::FLIER.card,
    names::SAVANNAH_LIONS,
    "white"
);
conspire_pair!(
    TWO_BLUE,
    ONE_BLUE,
    props::VANILLA.card,
    names::MERFOLK_OF_THE_PEARL_TRIDENT,
    "blue"
);
conspire_pair!(
    TWO_BLACK,
    ONE_BLACK,
    props::FLASH_CREATURE.card,
    names::SCATHE_ZOMBIES,
    "black"
);
conspire_pair!(TWO_RED, ONE_RED, names::GRAY_OGRE, names::HILL_GIANT, "red");
conspire_pair!(
    TWO_GREEN,
    ONE_GREEN,
    props::GREEN_CREATURE.card,
    names::BALDUVIAN_BEARS,
    "green"
);

/// Conspire's two witnesses for the first color of the face that has it, in WUBRG order. A
/// colorless spell can't conspire, so it has none.
fn conspire_witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let Some(face) = def.faces.iter().find(|face| {
        face.casting
            .iter()
            .any(|option| matches!(option, CastingOption::Conspire))
    }) else {
        return Vec::new();
    };
    let pairs: [(Colors, &'static Witness, &'static Witness); 5] = [
        (Colors::WHITE, &TWO_WHITE, &ONE_WHITE),
        (Colors::BLUE, &TWO_BLUE, &ONE_BLUE),
        (Colors::BLACK, &TWO_BLACK, &ONE_BLACK),
        (Colors::RED, &TWO_RED, &ONE_RED),
        (Colors::GREEN, &TWO_GREEN, &ONE_GREEN),
    ];
    pairs
        .into_iter()
        .find(|(color, ..)| face.colors.intersects(*color))
        .map_or_else(Vec::new, |(_, two, one)| vec![two, one])
}

/// The witnesses of `def`'s keyed ways: after Lightning Bolt to the opponent for spectacle
/// (an opponent lost life) and surge (a spell was cast this turn), a tapped creature for
/// web-slinging, a creature to return for beam me up, a card to discard for jump-start, a
/// discarded hand for mayhem, a creature to tap for harmonize, one to sacrifice for offering, squad's
/// mana and conspire's creatures.
pub(super) fn keyed_witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let mut found: Vec<&'static Witness> = conspire_witnesses(def);
    if def
        .faces
        .iter()
        .flat_map(|face| face.casting)
        .any(|option| matches!(option, CastingOption::Squad(_)))
    {
        found.push(&SQUAD_MANA);
    }
    let mut options = def.faces.iter().flat_map(|face| face.casting);
    if options.any(|option| {
        matches!(
            option,
            CastingOption::Replicate {
                parts: [CostPart::Chosen(CostAction::Tap, _)],
                ..
            }
        )
    }) {
        found.push(&REPLICATE_TAPS);
    }
    if def
        .faces
        .iter()
        .flat_map(|face| face.casting)
        .any(|option| matches!(option, CastingOption::RemoveCountersForReduction { .. }))
    {
        found.push(&COUNTERS_TO_REMOVE);
    }
    for option in def.faces.iter().flat_map(|face| face.casting) {
        let CastingOption::SquadCost(cost) = option else {
            continue;
        };
        if cost.parts().iter().any(|part| {
            matches!(
                part,
                CostPart::Chosen(CostAction::Exile, chosen) if chosen.zone == Zone::Graveyard
            )
        }) {
            found.push(&SQUAD_GRAVEYARD);
        } else if cost.parts().iter().any(|part| {
            matches!(
                part,
                CostPart::Chosen(CostAction::Discard, chosen) if chosen.zone == Zone::Hand
            )
        }) {
            found.push(&SQUAD_DISCARD);
        } else if !cost.mana.is_zero() {
            found.push(&SQUAD_MANA);
        }
    }
    let reducing = (def.faces.iter()).flat_map(|face| face.casting);
    for option in reducing {
        let CastingOption::Reduced { keyword, .. } = option else {
            continue;
        };
        match keyword {
            ReducingKeyword::Harmonize => found.push(&CREATURE_TO_TAP),
            ReducingKeyword::Offering => found.push(&CREATURE_TO_OFFER),
            ReducingKeyword::Emerge => {}
        }
    }
    // Mayhem without a cost: the discarded land is played from the graveyard (CR 702.187c).
    if (def.faces.iter())
        .flat_map(|face| face.abilities)
        .any(|ability| ability.self_play_zone().is_some())
    {
        found.push(&HAND_DISCARDED);
    }
    let keywords = (def.faces.iter())
        .flat_map(|face| face.casting)
        .filter_map(|option| option.cost_keyword());
    for keyword in keywords {
        let witness = match keyword {
            CostKeyword::Spectacle | CostKeyword::Surge => &DAMAGED_OPPONENT,
            CostKeyword::WebSlinging => &TAPPED_CREATURE,
            CostKeyword::BeamMeUp { .. } => &CREATURE_TO_RETURN,
            CostKeyword::JumpStart => &CARD_TO_DISCARD,
            CostKeyword::Mayhem => &HAND_DISCARDED,
            // Sneak is cast in its caster's declare blockers step, and freerunning and prowl after
            // an Assassin or a creature of the card's own types has dealt combat damage: each in
            // its own recipe, since a prelude can't answer what an attack asks
            // (`recipe::combat_cost_recipes`).
            CostKeyword::Sneak | CostKeyword::Freerunning | CostKeyword::Prowl => continue,
        };
        if !found.iter().any(|&w| std::ptr::eq(w, witness)) {
            found.push(witness);
        }
    }
    found
}
