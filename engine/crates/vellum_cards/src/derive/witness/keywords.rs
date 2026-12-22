//! Witnesses of the instructions that keywords define ([`KeywordEffect`]).

use vellum_card::definition::Shape;
use vellum_card::{AbilityKind, CardDef, FaceIx, Keywords, Types};
use vellum_scenario::{Action, P0, P1, Permanent};
use vellum_scenario_types::{ME, Resolve};

use super::Witness;
use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::derive::recipe::{Opening, Recipe, open_recipe};
use crate::{CARDS, names, props};

/// `KeywordEffect::Bolster`: two creatures of player 0's tied for the least toughness, a 3/1
/// and a 2/1, so that the player chooses which gets the counters (CR 701.39a).
pub(super) const TIED_CREATURES: Witness = Witness {
    words: "with two creatures tied for the least toughness",
    mine: &[
        Permanent::new(props::FLIER.card),
        Permanent::new(props::VANILLA.card),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// `KeywordEffect::Bolster`: a 2/1 that Holy Strength makes a 3/3 beside a 2/2, so that
/// bolster reading printed toughness would choose the 2/1 and reading toughness as continuous
/// effects leave it chooses the 2/2.
pub(super) const CHANGED_TOUGHNESS: Witness = Witness {
    words: "with a creature whose toughness an Aura raised",
    mine: &[
        Permanent::new(names::PLAINS),
        Permanent::new(props::VANILLA.card),
        Permanent::new(props::GREEN_CREATURE.card),
    ],
    theirs: &[],
    hand: &[names::HOLY_STRENGTH],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[
        ME.casts(names::HOLY_STRENGTH),
        ME.targets(props::VANILLA.card),
        Resolve,
    ],
};

/// The Elemental token Young Pyromancer creates, and the Eldrazi Spawn token Nest Invader
/// creates: creature tokens whose definitions a game has when those cards are in it.
const ELEMENTAL: &str = cards_2013::m14::young_pyromancer::ELEMENTAL.name;
const SPAWN: &str = crate::tokens::ELDRAZI_SPAWN.name;

/// `KeywordEffect::Populate`: one creature token, which populate copies without asking. The
/// card that creates it is in hand so that the game has its definition.
pub(super) const ONE_CREATURE_TOKEN: Witness = Witness {
    words: "with a creature token",
    mine: &[Permanent::token(ELEMENTAL)],
    theirs: &[],
    hand: &[names::YOUNG_PYROMANCER],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// `KeywordEffect::Populate`: two different creature tokens, so that the player chooses which
/// to copy (CR 701.36a), and one of the opponent's, which populate never copies.
pub(super) const TWO_CREATURE_TOKENS: Witness = Witness {
    words: "with two different creature tokens",
    mine: &[Permanent::token(ELEMENTAL), Permanent::token(SPAWN)],
    theirs: &[Permanent::token(ELEMENTAL)],
    hand: &[names::YOUNG_PYROMANCER, names::NEST_INVADER],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// `KeywordEffect::CreateAttached`: a creature that already has player 0's Monster Role, so a
/// new Role of player 0's on it puts the old one into the graveyard (CR 704.5z).
pub(super) const ROLE_ON_CREATURE: Witness = Witness {
    words: "with a creature that has a Role",
    mine: &[
        Permanent::new(names::MOUNTAIN),
        Permanent::new(props::VANILLA.card),
    ],
    theirs: &[],
    hand: &[names::MONSTROUS_RAGE],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[ME.casts(names::MONSTROUS_RAGE), Resolve],
};

/// `KeywordEffect::Incubate`: two untapped lands, enough to transform the Incubator.
pub(super) const MANA_TO_TRANSFORM: Witness = Witness {
    words: "with mana to transform an Incubator",
    mine: &[Permanent::new(names::PLAINS), Permanent::new(names::PLAINS)],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// A choice for each affected player needs candidates on both sides of
/// the battlefield to distinguish "each opponent" from "each player".
pub(super) fn player_choice(effect: &vellum_card::Effect) -> Option<&'static Witness> {
    use vellum_card::{Effect, Filter, Objects};
    let Effect::ForEachPlayer { effect, .. } = effect else {
        return None;
    };
    let Effect::Choose {
        among: Objects::InZoneOf { filter, .. },
        ..
    } = effect
    else {
        return None;
    };
    if *filter == Filter::Token
        || matches!(filter, Filter::All(parts) if parts.contains(&Filter::Token))
    {
        Some(&TOKEN_CHOICE)
    } else if *filter == Filter::Types(vellum_card::Types::PLANESWALKER) {
        Some(&WALKER_CHOICE)
    } else {
        None
    }
}

/// Two candidates make the player choose even when only one is needed.
const TOKEN_CHOICE: Witness = Witness {
    theirs: &[Permanent::token(ELEMENTAL), Permanent::token(SPAWN)],
    ..TWO_CREATURE_TOKENS
};

const WALKER_CHOICE: Witness = Witness {
    words: "with planeswalkers on both sides",
    mine: &[Permanent::new(props::PLANESWALKER.card)],
    theirs: &[
        Permanent::new(props::PLANESWALKER.card),
        Permanent::new(names::TEFERI_HERO_OF_DOMINARIA),
    ],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Late openings for face keywords (`DEVOID`, `CONVOKE`, `IMPROVISE`, and back-face `MENACE`
/// / `TRAMPLE`) whose `drop <KEYWORD>` mutants are not killed by the standard positions.
pub(super) fn keyword_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let front = def.front();
    let has_colored_mana =
        front.cost.symbols[..5].iter().any(|&n| n > 0) || !front.cost.hybrid.is_empty();
    // `Keywords::DEVOID`: Kozilek's Sentinel triggers on any colorless spell, so dropping
    // devoid from a spell with colored mana symbols stops the +1/+0 trigger.
    if front.keywords.contains(Keywords::DEVOID)
        && has_colored_mana
        && def.name != names::KOZILEKS_SENTINEL
    {
        let mut opening = Opening::new(
            def,
            Place::Hand,
            "cast devoid spell beside colorless trigger",
        );
        opening.permanent(P0, names::KOZILEKS_SENTINEL);
        opening.admit(def, names::KOZILEKS_SENTINEL);
        opening
            .stimuli
            .push(Stimulus::Try(Action::cast(P0, def.name)));
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
    // `Keywords::CONVOKE` (normal convoke spells that can spend mana): strip mana-producing
    // permanents and supply creatures matching the spell's cost so dropping convoke makes the
    // spell uncastable.
    if front.keywords.contains(Keywords::CONVOKE)
        && !front.cant_spend_mana()
        && (front.cost.generic > 0 || has_colored_mana)
        && let Some(opening) = convoke_opening(def)
    {
        out.push(opening);
    }
    // `Keywords::IMPROVISE`: keep only the basic lands for colored symbols and supply
    // artifacts for the generic cost so dropping improvise makes the spell uncastable.
    if front.keywords.contains(Keywords::IMPROVISE) && front.cost.generic > 0 {
        out.push(improvise_opening(def));
    }
    // Back-face `MENACE` / `TRAMPLE` on transforming or flip creatures: attack on the back
    // face into two distinct blockers so dropping either keyword changes combat.
    if matches!(def.shape, Shape::Transforming | Shape::Flip)
        && def.faces.get(1).is_some_and(|back| {
            back.types.contains(Types::CREATURE)
                && back
                    .keywords
                    .intersects(Keywords::MENACE.union(Keywords::TRAMPLE))
        })
        && let Some(mut opening) =
            open_recipe(def, Place::Battlefield(FaceIx::BACK), Recipe::Attack(P0))
    {
        opening.permanent(P1, props::VANILLA.card);
        opening.admit(def, props::VANILLA.card);
        opening.permanent(P1, names::BALDUVIAN_BEARS);
        opening.admit(def, names::BALDUVIAN_BEARS);
        opening.label = format!("{} on back face into two blockers", opening.label);
        out.push(opening);
    }
}

fn non_mana_permanents(opening: &Opening) -> Vec<Permanent> {
    opening.start.setup.players[P0.index()]
        .permanents
        .iter()
        .copied()
        .filter(|permanent| {
            CARDS.get(permanent.card).is_none_or(|card| {
                !card
                    .face(permanent.face)
                    .abilities
                    .iter()
                    .any(|a| a.kind() == AbilityKind::Mana)
            })
        })
        .collect()
}

fn convoke_opening(def: &'static CardDef) -> Option<Opening> {
    let front = def.front();
    let mut opening = Opening::new(def, Place::Hand, "cast with one convoke creature");
    let mut permanents = non_mana_permanents(&opening);
    let lands = [
        names::PLAINS,
        names::ISLAND,
        names::SWAMP,
        names::MOUNTAIN,
        names::FOREST,
        names::WASTES,
    ];
    if front.cost.generic > 0 {
        // Leave P0 one generic mana short in lands and supply a single colorless creature so
        // convoke is required and the ManaPayment choice is unambiguous.
        for (land, symbols) in lands.into_iter().zip(front.cost.symbols) {
            for _ in 0..symbols {
                permanents.push(Permanent::new(land));
            }
        }
        for (colors, count) in front.cost.hybrid.pairs() {
            let land = (0..5)
                .find(|&i| colors & (1u8 << i) != 0)
                .map(|i| lands[i])?;
            for _ in 0..count {
                permanents.push(Permanent::new(land));
            }
        }
        for _ in 1..front.cost.generic {
            permanents.push(Permanent::new(names::ISLAND));
        }
        permanents.push(Permanent::new(props::COLORLESS_CREATURE.card));
        opening.admit(def, props::COLORLESS_CREATURE.card);
    } else {
        // Zero generic mana: replace one colored pip with a single creature of that color.
        let color_creatures = [
            props::FLIER.card,
            props::VANILLA.card,
            names::DROSS_PROWLER,
            names::HILL_GIANT,
            props::GREEN_CREATURE.card,
            props::GREEN_WHITE_CREATURE.card,
        ];
        let mut replaced = false;
        for (i, (land, symbols)) in lands.into_iter().zip(front.cost.symbols).enumerate() {
            let mut count = symbols;
            if !replaced && i < 5 && count > 0 {
                let color = 1u8 << i;
                let creature = color_creatures
                    .into_iter()
                    .filter(|&name| name != def.name)
                    .find(|name| {
                        CARDS
                            .get(name)
                            .is_some_and(|card| card.front().colors.0 & color != 0)
                    })?;
                permanents.push(Permanent::new(creature));
                opening.admit(def, creature);
                count -= 1;
                replaced = true;
            }
            for _ in 0..count {
                permanents.push(Permanent::new(land));
            }
        }
        if !replaced {
            return None;
        }
    }
    opening.start.setup.players[P0.index()].permanents = Vec::leak(permanents);
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

fn improvise_opening(def: &'static CardDef) -> Opening {
    let front = def.front();
    let mut opening = Opening::new(def, Place::Hand, "cast with one improvise artifact");
    let mut permanents = non_mana_permanents(&opening);
    let lands = [
        names::PLAINS,
        names::ISLAND,
        names::SWAMP,
        names::MOUNTAIN,
        names::FOREST,
        names::WASTES,
    ];
    for (land, symbols) in lands.into_iter().zip(front.cost.symbols) {
        for _ in 0..symbols {
            permanents.push(Permanent::new(land));
        }
    }
    for _ in 1..front.cost.generic {
        permanents.push(Permanent::new(names::ISLAND));
    }
    permanents.push(Permanent::new(props::ARTIFACT.card));
    opening.admit(def, props::ARTIFACT.card);
    opening.start.setup.players[P0.index()].permanents = Vec::leak(permanents);
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    opening.stimuli.push(Stimulus::Keep);
    opening
}
