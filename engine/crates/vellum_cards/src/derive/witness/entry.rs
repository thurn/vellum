//! Witnesses for the choices a creature makes as it enters or as its enters trigger resolves:
//! devour's and exploit's sacrifices, amplify's reveal, a creature entering after it for
//! evolve, the creatures soulbond may pair it with, and the permanent champion exiles.

use vellum_card::{Amount, EntryAction, KeywordEffect, Node, Rewrite, Types};
use vellum_engine::card::{Behavior, CardDef, Effect};
use vellum_scenario::{Action, P0, Permanent};
use vellum_scenario_types::{ME, Resolve};

use super::Witness;
use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::derive::recipe::Opening;
use crate::{CARDS, names, props};

/// Devour and exploit with one creature of player 0's to sacrifice besides the card, so that
/// sacrificing it or not changes the counters or the exploit trigger (CR 702.82a, 702.110a).
const ONE_CREATURE: Witness = Witness {
    words: "with a creature to sacrifice",
    mine: &[Permanent::new(props::VANILLA.card)],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Devour and exploit with two creatures of player 0's, so that devour's count and per-creature
/// multiplier are told apart, and exploit's limit of one is seen.
const TWO_CREATURES: Witness = Witness {
    words: "with two creatures to sacrifice",
    mine: &[
        Permanent::new(props::VANILLA.card),
        Permanent::new(props::FLIER.card),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Devour for a card that counts the Goblins among what it devoured: a Goblin beside a creature that
/// is none, so that the count is told apart from everything devoured (CR 702.82b).
const GOBLIN_AND_ANOTHER: Witness = Witness {
    words: "with a Goblin and another creature to sacrifice",
    mine: &[
        Permanent::new(names::RAGING_GOBLIN),
        Permanent::new(props::VANILLA.card),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Amplify with two cards in player 0's hand that share a creature type with any creature, two
/// changelings (CR 702.73a), so that the number revealed and the counters for each are told
/// apart (CR 702.38a). The starting positions already give it a hand with none to reveal.
const TWO_TO_REVEAL: Witness = Witness {
    words: "with two changeling cards in hand",
    mine: &[],
    theirs: &[],
    hand: &[names::WOODLAND_CHANGELING, names::WOODLAND_CHANGELING],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// "As this enters, discard any number of creature cards" for keyword counters
/// ([`EntryAction::DiscardForCounters`]): cards that have every such keyword between them, two of
/// them flying, so that each kind of counter and one of a kind are told apart, and a card with none.
const KEYWORDS_TO_DISCARD: Witness = Witness {
    words: "with creature cards of every keyword in hand",
    mine: &[],
    theirs: &[],
    hand: &[
        names::ZETALPA_PRIMAL_DAWN,
        names::AERIAL_RESPONDER,
        names::BASSARA_TOWER_ARCHER,
        names::BOGGART_BRUTE,
        names::TYPHOID_RATS,
        names::YOUTHFUL_KNIGHT,
        names::RAGING_GOBLIN,
        props::VANILLA.card,
    ],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// The witnesses of `def`'s entering choices: a devour or amplify replacement or an exploit
/// instruction on any face. The starting positions already give the card no other creature
/// (none to sacrifice), no card in hand to reveal and, for exploit, the card itself as the
/// only choice.
pub(super) fn entry_witnesses(def: &CardDef) -> &'static [&'static Witness] {
    let abilities = || (def.faces.iter()).flat_map(|face| face.abilities.iter().chain(face.grants));
    let reveals = abilities().any(|ability| {
        ability.replacement().is_some_and(|r| {
            matches!(
                r.rewrite,
                Rewrite::ForEach {
                    action: EntryAction::RevealFromHand,
                    ..
                }
            )
        })
    });
    if reveals {
        return &[&TWO_TO_REVEAL];
    }
    let discards = abilities().any(|ability| {
        ability.replacement().is_some_and(|r| {
            matches!(
                r.rewrite,
                Rewrite::ForEach {
                    action: EntryAction::DiscardForCounters(_),
                    ..
                }
            )
        })
    });
    if discards {
        return &[&KEYWORDS_TO_DISCARD];
    }
    let uncounters = abilities().any(|ability| {
        ability.replacement().is_some_and(|r| {
            matches!(
                r.rewrite,
                Rewrite::ForEach {
                    action: EntryAction::RemoveAllCounters | EntryAction::RemoveEveryCounter,
                    ..
                }
            )
        })
    });
    if uncounters {
        return &[&super::COUNTERS];
    }
    let sacrifices = abilities().any(|ability| {
        let devours = ability.replacement().is_some_and(|r| {
            matches!(
                r.rewrite,
                Rewrite::ForEach {
                    action: EntryAction::Sacrifice
                        | EntryAction::SacrificeForThatMany
                        | EntryAction::SacrificeForSize,
                    ..
                }
            )
        });
        let exploits = match ability.body() {
            Behavior::Data(effect) => {
                effect.any(&|e| matches!(e, Effect::Keyword(KeywordEffect::Exploit)))
            }
            Behavior::Custom(_) => false,
        };
        devours || exploits
    });
    let mut counts_some = false;
    def.walk(&mut |node| {
        counts_some |= matches!(node, Node::Amount(Amount::DevouredMatching(..)));
    });
    if counts_some {
        &[&ONE_CREATURE, &TWO_CREATURES, &GOBLIN_AND_ANOTHER]
    } else if sacrifices {
        &[&ONE_CREATURE, &TWO_CREATURES]
    } else {
        &[]
    }
}

/// Evolve (CR 702.100a): before the opening, player 0 casts Grizzled Outrider, a 5/5, which is
/// greater in power and toughness than an evolve creature already on the battlefield with the
/// counters its cost removes, so the evolve trigger is on the stack as the opening starts and
/// resolves in it. Where the card is still in hand, the 5/5 is only a creature it later
/// compares with.
const GREATER_CREATURE: Witness = Witness {
    words: "after a 5/5 creature entered",
    mine: &[Permanent::new(names::FOREST); 5],
    theirs: &[],
    hand: &[names::GRIZZLED_OUTRIDER],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[ME.casts(names::GRIZZLED_OUTRIDER), Resolve],
};

/// The witnesses of `def`'s evolve abilities ([`vellum_card::Ability::evolve`]).
pub(super) fn evolve_witnesses(def: &CardDef) -> &'static [&'static Witness] {
    let evolves = (def.faces.iter())
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .any(vellum_card::Ability::is_evolve);
    if evolves { &[&GREATER_CREATURE] } else { &[] }
}

/// Openings for evolve creatures on the battlefield: cast two creatures whose power or
/// toughness still exceeds the evolve creature after its first +1/+1 counter, so evolve
/// triggers twice and distinguishes `Leaves`, `Subject::This`, and one-shot (`delayed`)
/// mutations in one play.
pub(super) fn evolve_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        if !face.abilities.iter().any(vellum_card::Ability::is_evolve) {
            continue;
        }
        let min_p = face.power.unwrap_or(0).saturating_add(1);
        let min_t = face.toughness.unwrap_or(0).saturating_add(1);
        let fits = |card: &&CardDef| {
            let f = card.front();
            card.name != def.name
                && f.types.contains(Types::CREATURE)
                && f.cost.x == 0
                && f.additional_cost.is_empty()
                && f.cast_condition.is_none()
                && f.cost.mana_value() <= 8
                && (f.power.is_some_and(|p| p > min_p) || f.toughness.is_some_and(|t| t > min_t))
        };
        let Some(creature) = CARDS
            .get(names::GRIZZLED_OUTRIDER)
            .filter(fits)
            .or_else(|| crate::derive::partner_cards().iter().copied().find(fits))
        else {
            continue;
        };
        let mut opening = Opening::new(def, place, "cast two larger creatures for evolve");
        let cost = creature.front().cost;
        let setup = &mut opening.start.setup.players[P0.index()];
        setup.hand = Vec::leak([setup.hand, &[creature.name, creature.name]].concat());
        opening.admit(def, creature.name);
        for _ in 0..usize::from(cost.generic) * 2 {
            opening.permanent(P0, names::FOREST);
        }
        for (land, symbols) in [
            names::PLAINS,
            names::ISLAND,
            names::SWAMP,
            names::MOUNTAIN,
            names::FOREST,
            names::WASTES,
        ]
        .into_iter()
        .zip(cost.symbols)
        {
            for _ in 0..usize::from(symbols) * 2 {
                opening.permanent(P0, land);
            }
        }
        opening.stimuli.extend([
            Stimulus::Try(Action::cast(P0, creature.name)),
            Stimulus::Try(Action::cast(P0, creature.name)),
        ]);
        out.push(opening);
    }
    out
}

/// Champion with one changeling (CR 702.73a) of player 0's, which every champion card may exile,
/// beside a creature that no quality but "creature" accepts, so that exiling it or not is told
/// apart, and what may be exiled is seen.
const CHANGELING_AND_ANOTHER: Witness = Witness {
    words: "with a changeling and another creature",
    mine: &[
        Permanent::new(names::WOODLAND_CHANGELING),
        Permanent::new(props::VANILLA.card),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// The witnesses of `def`'s champion ability ([`vellum_card::Ability::champion`]). The starting
/// positions already give it nothing to exile.
pub(super) fn champion_witnesses(def: &CardDef) -> &'static [&'static Witness] {
    let champions = (def.faces.iter())
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .any(vellum_card::Ability::is_champion);
    if champions {
        &[&CHANGELING_AND_ANOTHER]
    } else {
        &[]
    }
}

/// The witnesses of `def`'s soulbond abilities ([`vellum_card::Ability::soulbond`]): one and
/// two other creatures of player 0's to pair with as it enters, so that pairing or not, and
/// with which, changes the creatures' power and toughness (CR 702.95a), and a creature
/// entering after it for its second ability. The starting positions give it none to pair with.
pub(super) fn soulbond_witnesses(def: &CardDef) -> &'static [&'static Witness] {
    let bonds = (def.faces.iter())
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .any(|ability| ability.is_soulbond() || ability.is_soulbond_other());
    if bonds {
        &[&ONE_CREATURE, &TWO_CREATURES, &GREATER_CREATURE]
    } else {
        &[]
    }
}
