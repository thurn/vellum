//! Witnesses for amounts read over a set of objects: "the greatest [stat] among" and "the
//! number of basic land types among".

use std::cell::Cell;

use vellum_card::{Amount, Effect, Filter, Node, Objects, Quality, Stat, Types};
use vellum_engine::Zone;
use vellum_engine::card::CardDef;
use vellum_scenario::Permanent;

use super::Witness;
use super::followed::Followed;
use crate::{names, props};

/// Savannah Lions, a 2/1 with mana value 1, under player 0's control: its power is greater
/// than its toughness and its mana value, so a mutant that reads the greatest toughness or
/// mana value in place of the greatest power, or the reverse, differs.
const POWER_OVER_TOUGHNESS: Witness = Witness {
    words: "with a 2/1 of mana value 1",
    mine: &[Permanent::new(names::SAVANNAH_LIONS)],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Gray Ogre, a 2/2 with mana value 3, under player 0's control: a mutant that reads the
/// greatest toughness in place of the greatest mana value, or the reverse, differs.
const MANA_VALUE_OVER_TOUGHNESS: Witness = Witness {
    words: "with a 2/2 of mana value 3",
    mine: &[Permanent::new(names::GRAY_OGRE)],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Dryad Arbor and a Forest under player 0's control: one basic land type between them
/// (CR 305.6), and two card types, land and creature. A mutant that counts card types in place
/// of basic land types differs.
const ARBOR_AND_FOREST: Witness = Witness {
    words: "with Dryad Arbor and a Forest",
    mine: &[
        Permanent::new(names::DRYAD_ARBOR),
        Permanent::new(names::FOREST),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Two Grizzly Bears (2/2) under player 0's control: count is 2, while distinct powers and
/// distinct names are each 1, and any multiplied count is above zero.
const TWO_SAME_POWER: Witness = Witness {
    words: "with two 2/2 creatures of the same name",
    mine: &[
        Permanent::new(names::GRIZZLY_BEARS),
        Permanent::new(names::GRIZZLY_BEARS),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Three creatures of player 0's so that halving their count rounds up to 2 and down to 1.
const ODD_CREATURES: Witness = Witness {
    words: "with three creatures",
    mine: &[
        Permanent::new(names::EAGER_CADET),
        Permanent::new(names::GRIZZLY_BEARS),
        Permanent::new(names::SAVANNAH_LIONS),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// The witnesses of the greatest, least and distinct-land-type amounts `def` reads, each once.
pub(super) fn aggregate_witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let (mut greatest, mut domain) = (false, false);
    def.walk(&mut |node| match node {
        Node::Amount(
            Amount::Greatest(Stat::Power | Stat::Toughness | Stat::ManaValue, _)
            | Amount::Least(Stat::Power | Stat::Toughness | Stat::ManaValue, _),
        ) => {
            greatest = true;
        }
        Node::Amount(Amount::Distinct(Quality::BasicLandType, _)) => domain = true,
        _ => {}
    });
    let mut found = Vec::new();
    if greatest {
        found.extend([&POWER_OVER_TOUGHNESS, &MANA_VALUE_OVER_TOUGHNESS]);
    }
    if domain {
        found.push(&ARBOR_AND_FOREST);
    }
    found
}

/// Extra cards in player 0's graveyard (a creature and a sorcery, beside the default instant)
/// so player 0 has three cards of distinct types there while player 1 has one sorcery: player,
/// card-type filter and scaling mutants on graveyard counts all differ.
const MORE_IN_OWN_GRAVEYARD: Witness = Witness {
    words: "with three cards in your graveyard",
    mine: &[],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[props::VANILLA.card, props::SORCERY.card],
    mine_library: &[],
    prelude: &[],
};

/// Two tapped fliers and an untapped ground creature under player 0's control (3 creatures,
/// 2 fliers, 2 tapped, 1 untapped) against player 1's 2 creatures (1 untapped flier, 1 tapped
/// ground creature), so player, flying, tapped and scaling mutants on battlefield counts differ.
const CONTRASTING_OWN_CREATURES: Witness = Witness {
    words: "with contrasting creatures of your own",
    mine: &[
        Permanent::new(props::FLIER.card).tapped(),
        Permanent::new(props::FLIER.card).tapped(),
        Permanent::new(props::VANILLA.card),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Four extra Plains in player 0's hand (seven cards total against player 1's three), so
/// hand-size thresholds up to seven hold and `You` vs `EachOpponent` hand counts differ.
const FULL_HAND: Witness = Witness {
    words: "with seven cards in hand",
    mine: &[],
    theirs: &[],
    hand: &[names::PLAINS; 4],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Two distinct extra creatures not in the default starting position so sacrificing one
/// creature is unambiguous and differs from sacrificing two.
const TWO_EXTRA_CREATURES: Witness = Witness {
    words: "with two extra creatures",
    mine: &[
        Permanent::new(names::SAVANNAH_LIONS),
        Permanent::new(names::EAGER_CADET),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Two extra artifacts under player 0's control so artifact counts differ between `You` and
/// `EachOpponent` and sacrificing one artifact differs from sacrificing two.
const EXTRA_ARTIFACTS: Witness = Witness {
    words: "with extra artifacts of your own",
    mine: &[
        Permanent::new(props::ARTIFACT.card),
        Permanent::new(names::ORNITHOPTER),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Later aggregate witnesses played after the standard openings so existing scenario numbers
/// stay unchanged: distinct powers or names, scaled counts, halved odd amounts and contrasting
/// graveyard, battlefield and hand counts.
pub(super) fn late_aggregate_witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let (mut same_power_or_name, mut halved) = (false, false);
    let (mut graveyard_count, mut battlefield_count, mut hand_count) = (false, false, false);
    def.walk(&mut |node| match node {
        Node::Amount(Amount::Distinct(Quality::Power | Quality::Name, _)) => {
            same_power_or_name = true;
        }
        Node::Amount(Amount::Times(_, of) | Amount::Plus(_, of))
            if matches!(of, Amount::Count(_)) =>
        {
            same_power_or_name = true;
        }
        Node::Amount(Amount::Half { .. } | Amount::Fraction { .. }) => halved = true,
        Node::Amount(Amount::Count(objects)) => match *objects {
            Objects::CardsIn { zones, .. } => {
                graveyard_count |= zones.contains(&Zone::Graveyard);
                battlefield_count |= zones.contains(&Zone::Battlefield);
                hand_count |= zones.contains(&Zone::Hand);
            }
            Objects::InZoneOf { zone, .. } | Objects::All { zone, .. } => match zone {
                Zone::Graveyard => graveyard_count = true,
                Zone::Battlefield => battlefield_count = true,
                Zone::Hand => hand_count = true,
                _ => {}
            },
            _ => {}
        },
        _ => {}
    });
    let mut found = Vec::new();
    if same_power_or_name {
        found.push(&TWO_SAME_POWER);
    }
    if halved {
        found.push(&ODD_CREATURES);
        found.push(&super::PAYER_EXACT[19]);
    }
    if graveyard_count {
        found.push(&MORE_IN_OWN_GRAVEYARD);
    }
    if battlefield_count {
        found.push(&CONTRASTING_OWN_CREATURES);
    }
    if hand_count {
        found.push(&FULL_HAND);
    }
    found
}

/// Boundary aggregate witnesses appended at the end of `late_openings` so existing scenario
/// numbers stay unchanged: distinct-quality counts over graveyard/battlefield/hand, extra
/// artifacts for artifact counts or sacrifice-1, and extra creatures for sacrifice-1.
pub(in crate::derive) fn boundary_followed(def: &CardDef) -> Vec<Followed> {
    let (mut graveyard_distinct, mut battlefield_distinct, mut hand_distinct) =
        (false, false, false);
    let mut artifact_count = false;
    def.walk(&mut |node| match node {
        Node::Amount(Amount::Distinct(quality, objects))
            if !matches!(quality, Quality::Power | Quality::Name) =>
        {
            match **objects {
                Objects::CardsIn { zones, .. } => {
                    graveyard_distinct |= zones.contains(&Zone::Graveyard);
                    battlefield_distinct |= zones.contains(&Zone::Battlefield);
                    hand_distinct |= zones.contains(&Zone::Hand);
                }
                Objects::InZoneOf { zone, .. } | Objects::All { zone, .. } => match zone {
                    Zone::Graveyard => graveyard_distinct = true,
                    Zone::Battlefield => battlefield_distinct = true,
                    Zone::Hand => hand_distinct = true,
                    _ => {}
                },
                _ => {}
            }
        }
        Node::Amount(Amount::Count(Objects::All {
            zone: Zone::Battlefield,
            filter,
        })) => {
            filter.walk(&mut |part| {
                if let Node::Filter(Filter::Types(t)) = part
                    && t.contains(Types::ARTIFACT)
                {
                    artifact_count = true;
                }
            });
        }
        _ => {}
    });
    let (artifact_sac, creature_sac) = (Cell::new(false), Cell::new(false));
    for effect in def
        .faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .flat_map(vellum_card::Ability::data_effects)
    {
        effect.any(&|instruction| {
            if let Effect::SacrificeChosen {
                filter,
                count: Amount::Fixed(1),
                ..
            } = *instruction
            {
                let mut wants_artifact = false;
                let mut wants_creature = false;
                let mut has_subtype = false;
                filter.walk(&mut |part| match part {
                    Node::Filter(Filter::Types(t)) => {
                        if t.contains(Types::ARTIFACT) {
                            wants_artifact = true;
                        }
                        if t.contains(Types::CREATURE) {
                            wants_creature = true;
                        }
                    }
                    Node::Filter(Filter::SubtypeWord(_)) => has_subtype = true,
                    _ => {}
                });
                if wants_artifact {
                    artifact_sac.set(true);
                }
                if wants_creature && !has_subtype {
                    creature_sac.set(true);
                }
            }
            false
        });
    }
    artifact_count |= artifact_sac.get();
    let mut found: Vec<&'static Witness> = Vec::new();
    if graveyard_distinct {
        found.push(&MORE_IN_OWN_GRAVEYARD);
    }
    if battlefield_distinct {
        found.push(&CONTRASTING_OWN_CREATURES);
    }
    if creature_sac.get() {
        found.push(&TWO_EXTRA_CREATURES);
    }
    if hand_distinct {
        found.push(&FULL_HAND);
    }
    if artifact_count {
        found.push(&EXTRA_ARTIFACTS);
    }
    found
        .into_iter()
        .map(|witness| Followed {
            witness,
            only: None,
            then: None,
        })
        .collect()
}
