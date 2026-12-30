//! The mana sources a generated scenario needs beyond the usual lands, so that its card's costs
//! can be paid.

use vellum_card::{
    Ability, Amount, Behavior, CardDef, CastingOption, ChoiceEffect, Condition, CostAction,
    CostPart, Effect, Face, FaceIx, Filter, ManaColor, ManaCost, Node, PaidAmount, PickLimit,
    Players, TargetKind, Types, Zone,
};

use super::{LANDS, Place, without};
use crate::names;

/// The lands offered in a generated opening before the scenario adds other permanents.
pub(super) fn starting_lands(def: &'static CardDef, place: Place) -> Vec<&'static str> {
    if let Place::Mana(_, land) = place {
        return vec![land];
    }
    let mut lands = without(LANDS, def.name);
    lands.extend(more_lands(def, place));
    lands.extend(turn_up_lands(def));
    distinguish_sacrificable_lands(def, &mut lands);
    lands
}

/// Supplement the base lands for the card's colored costs: a Mountain for each {R} and a Forest
/// for each {G}, and the Plains, Islands or Swamps that a cost needs beyond those in [`LANDS`],
/// as Doomsday's {B}{B}{B} needs a third Swamp. Battlefield openings also need to pay the
/// visible face's activation costs. Each {S} takes a snow-covered land, and so does a card that asks
/// of the snow mana spent.
fn more_lands(def: &'static CardDef, place: Place) -> Vec<&'static str> {
    let abilities = match place {
        Place::Battlefield(face) => def.face(face).abilities,
        _ => &[],
    };
    let most = |color: ManaColor| {
        // The costs that cast the card from a graveyard: escape's and flashback's, and an
        // option a permission casts it from there with, as blitz's.
        let escape = def
            .faces
            .iter()
            .flat_map(|face| face.casting.iter().map(move |option| (face, option)))
            .filter(|(face, option)| {
                place == Place::Graveyard
                    && (option.from_graveyard()
                        || face.casts_self_using(Zone::Graveyard, option.option_kind()))
            })
            .map(|(_, option)| option.cost());
        let printed = def.faces.iter().map(|face| {
            let symbols = |cost: ManaCost| u16::from(cost.symbols[color.index()]);
            // A spell can pay both kickers in the same cast.
            let kicker: u16 = face
                .casting
                .iter()
                .filter_map(|option| match *option {
                    CastingOption::Kicker { cost, .. }
                    | CastingOption::Additional { cost, .. }
                    | CastingOption::AdditionalForFlash { cost, .. } => Some(symbols(cost)),
                    _ => None,
                })
                .sum();
            // Enough of the only kind that may pay for X to announce a nonzero X.
            let x = if face.x_mana() == Some(color)
                || (face.x_colors()).is_some_and(|colors| colors.0 & 1 << color.index() != 0)
            {
                u16::from(face.cost.x)
            } else {
                0
            };
            symbols(face.cost) + x + kicker + most_mode_mana(face, symbols)
        });
        printed
            .chain(escape.map(|cost| u16::from(cost.symbols[color.index()])))
            .chain(
                abilities
                    .iter()
                    .filter(|ability| ability.zones().contains(Zone::Battlefield))
                    .map(|ability| {
                        let cost = ability.cost();
                        // Leave enough mana of the required kind to announce a nonzero X.
                        let x = if cost.spend_only_on_x() == Some(color) {
                            cost.mana.x
                        } else {
                            0
                        };
                        u16::from(cost.mana.symbols[color.index()]) + u16::from(x)
                    }),
            )
            .max()
            .unwrap_or(0)
    };
    let mut lands = Vec::new();
    for (color, land) in [
        (ManaColor::White, names::PLAINS),
        (ManaColor::Blue, names::ISLAND),
        (ManaColor::Black, names::SWAMP),
    ] {
        let have = LANDS.iter().filter(|&&l| l == land).count();
        lands.extend(vec![land; usize::from(most(color)).saturating_sub(have)]);
    }
    lands.extend(vec![names::MOUNTAIN; usize::from(most(ManaColor::Red))]);
    lands.extend(vec![names::FOREST; usize::from(most(ManaColor::Green))]);
    // An {S} takes the mana of a snow permanent, whatever the other lands make.
    let snow = abilities
        .iter()
        .filter(|ability| ability.zones().contains(Zone::Battlefield))
        .map(|ability| usize::from(ability.cost().mana.snow()))
        .max()
        .unwrap_or(0)
        .max(snow_to_cast(def));
    lands.extend(vec![names::SNOW_COVERED_ISLAND; snow]);
    if asks_colored_snow(def) {
        lands.extend(SNOW_LANDS);
    }
    let total = def
        .faces
        .iter()
        .map(|face| {
            let total = |cost: ManaCost| u16::try_from(cost.total(0)).unwrap_or(u16::MAX);
            // Beside the printed cost, as Secret of Bloodbending's "you may waterbend {10}".
            let mut extra = most_mode_mana(face, total);
            for option in face.casting {
                if let CastingOption::Additional { cost, .. }
                | CastingOption::AdditionalForFlash { cost, .. } = *option
                {
                    extra += total(cost);
                }
            }
            usize::try_from(face.cost.total(0)).unwrap_or(0) + usize::from(extra)
        })
        .max()
        .unwrap_or(0);
    lands.extend(std::iter::repeat_n(
        names::PLAINS,
        total.saturating_sub(LANDS.len() + lands.len()),
    ));
    without(&lands, def.name)
}

/// Give scripts distinct names for the lands a card can make a player sacrifice or choose to
/// keep, by its effect or as a cost paid beside the mana cost, as entwine's. A tapped land and an
/// untapped one of the same name can lead to different positions, so a script that names one of
/// them does not say which it means.
fn distinguish_sacrificable_lands(def: &CardDef, lands: &mut [&'static str]) {
    let chooses_among_lands = def
        .faces
        .iter()
        .flat_map(|face| face.abilities)
        .any(|ability| {
            matches!(ability.body(), Behavior::Data(effect) if effect.any(&|instruction| {
                match instruction {
                    Effect::SacrificeChosen {
                        filter: Filter::Types(types),
                        count: Amount::X,
                        ..
                    } => *types == Types::LAND,
                    // "Each player chooses six lands they control."
                    Effect::ChooseCards {
                        player: Players::ThatPlayer,
                        limit: PickLimit::Exactly,
                        ..
                    }
                    | Effect::Choice(ChoiceEffect::KeepAmountSacrificeRest { .. }) => true,
                    _ => false,
                }
            }))
        });
    let paid_beside_mana = def
        .faces
        .iter()
        .flat_map(|face| face.casting)
        .filter(|option| {
            matches!(
                option,
                CastingOption::Entwine { .. }
                    | CastingOption::Additional { .. }
                    | CastingOption::AdditionalForFlash { .. }
            )
        })
        .flat_map(|option| option.parts())
        .any(|part| {
            matches!(
                part,
                CostPart::Chosen(CostAction::Sacrifice, chosen)
                    if chosen.filter == Filter::Types(Types::LAND)
            )
        });
    if chooses_among_lands || paid_beside_mana {
        distinguish_lands(lands);
    }
}

/// Three more lands of each color that turning `def` face up costs, for a card that then has a
/// spell to target. Its run turns it up in response to a spell on the turn it was cast face
/// down, and the {3} paid for that may have tapped three lands of one of those colors.
fn turn_up_lands(def: &CardDef) -> Vec<&'static str> {
    let targets_spells = (def.faces.iter().flat_map(|face| face.abilities))
        .flat_map(crate::derive::instructions)
        .any(|(_, targets)| {
            targets
                .iter()
                .any(|t| matches!(t.kind, TargetKind::Spell | TargetKind::SpellOrPermanent))
        });
    let costs = def.faces.iter().flat_map(|face| face.casting);
    let turn_up: Vec<ManaCost> = costs
        .filter_map(|option| match *option {
            CastingOption::Morph(cost)
            | CastingOption::Megamorph(cost)
            | CastingOption::Disguise(cost) => Some(cost.mana),
            _ => None,
        })
        .collect();
    let mut lands = Vec::new();
    for (color, land) in [
        (ManaColor::White, names::PLAINS),
        (ManaColor::Blue, names::ISLAND),
        (ManaColor::Black, names::SWAMP),
        (ManaColor::Red, names::MOUNTAIN),
        (ManaColor::Green, names::FOREST),
    ] {
        let needed = turn_up.iter().any(|cost| cost.symbols[color.index()] > 0);
        if targets_spells && needed {
            lands.extend([land; 3]);
        }
    }
    lands
}

/// Replace repeated basic lands with differently named lands that make the same color.
pub(in crate::derive) fn distinguish_lands(lands: &mut [&'static str]) {
    let variants = [
        [
            names::PLAINS,
            names::SNOW_COVERED_PLAINS,
            names::SAVANNAH,
            names::SCRUBLAND,
        ],
        [
            names::ISLAND,
            names::SNOW_COVERED_ISLAND,
            names::TUNDRA,
            names::UNDERGROUND_SEA,
        ],
        [
            names::SWAMP,
            names::SNOW_COVERED_SWAMP,
            names::BAYOU,
            names::OVERGROWN_TOMB,
        ],
        [
            names::MOUNTAIN,
            names::SNOW_COVERED_MOUNTAIN,
            names::PLATEAU,
            names::BADLANDS,
        ],
        [
            names::FOREST,
            names::SNOW_COVERED_FOREST,
            names::TAIGA,
            names::STOMPING_GROUND,
        ],
    ];
    for [basic, second, third, fourth] in variants {
        let copies = lands.iter_mut().filter(|land| **land == basic).skip(1);
        for (land, variant) in copies.zip([second, third, fourth]) {
            *land = variant;
        }
    }
}

/// A snow-covered land of each color, for a card that asks whether snow mana of a spell's own color was
/// spent on it.
const SNOW_LANDS: [&str; 5] = [
    names::SNOW_COVERED_PLAINS,
    names::SNOW_COVERED_ISLAND,
    names::SNOW_COVERED_SWAMP,
    names::SNOW_COVERED_MOUNTAIN,
    names::SNOW_COVERED_FOREST,
];

/// How many snow-covered lands casting the card uses: one for each {S} of its most expensive cost, or
/// two for a card that counts the snow mana spent on it. Two is a number that no rule about one mana
/// and none about all of the mana gives.
fn snow_to_cast(def: &CardDef) -> usize {
    let costs = (def.faces.iter())
        .flat_map(|face| std::iter::once(face.cost).chain(face.casting.iter().map(|o| o.cost())));
    let symbols = costs
        .map(|cost| usize::from(cost.snow()))
        .max()
        .unwrap_or(0);
    let mut counts = false;
    def.walk(&mut |node| {
        counts |= matches!(
            node,
            Node::Amount(Amount::Paid(PaidAmount::SnowManaSpent))
                | Node::Condition(Condition::SpentSnowMana)
        );
    });
    symbols.max(if counts { 2 } else { 0 })
}

fn asks_colored_snow(def: &CardDef) -> bool {
    let mut asks = false;
    def.walk(&mut |node| {
        asks |= matches!(node, Node::Condition(Condition::SpentSnowManaOfSpellsColor));
    });
    asks
}

/// An opening funds the most expensive set of mode picks for each kind of mana, so
/// every tier can appear among the answers the generator walks.
fn most_mode_mana(face: &Face, amount: impl Fn(ManaCost) -> u16) -> u16 {
    let Some(modal) = face.spell_ability().and_then(Ability::modes) else {
        return 0;
    };
    if !modal.has_mode_costs() {
        return 0;
    }
    let mut costs: Vec<_> = modal.modes.iter().map(|mode| amount(mode.cost)).collect();
    costs.sort_unstable_by(|a, b| b.cmp(a));
    let picks = modal.extra.map_or(modal.choose.max, |extra| extra.max);
    if modal.escalates() {
        return amount(modal.escalate) * u16::from(picks.saturating_sub(1));
    }
    if modal.repeat {
        return costs.first().copied().unwrap_or(0) * u16::from(picks);
    }
    costs.into_iter().take(usize::from(picks)).sum()
}

/// How many one-mana colorless sources can be needed in one payment. An additional
/// cost can be paid alongside the printed or an alternative cost.
pub(super) fn colorless_symbols(def: &CardDef, place: Place) -> usize {
    let symbols = |cost: ManaCost| usize::from(cost.symbols[ManaColor::Colorless.index()]);
    let casting = def.faces.iter().map(|face| {
        let mut base = symbols(face.cost);
        let mut additional = 0;
        for &option in face.casting {
            if option.is_alternative() {
                base = base.max(symbols(option.cost()));
            } else {
                additional += symbols(option.cost());
            }
        }
        base + additional
            + usize::from(most_mode_mana(face, |cost| {
                u16::from(cost.symbols[ManaColor::Colorless.index()])
            }))
    });
    let (face, zone) = match place {
        Place::Hand => (FaceIx::FRONT, Zone::Hand),
        Place::Battlefield(face) | Place::Mana(face, _) => (face, Zone::Battlefield),
        Place::Graveyard => (FaceIx::FRONT, Zone::Graveyard),
        Place::Exile => (FaceIx::FRONT, Zone::Exile),
    };
    let activations = def
        .face(face)
        .abilities
        .iter()
        .filter(|ability| ability.zones().contains(zone))
        .map(|ability| symbols(ability.cost().mana));
    casting.chain(activations).max().unwrap_or_default()
}

/// Mana-producing permanents for a spell that accepts only mana produced by permanents of
/// certain card types ([`Ability::spend_only_mana_from`], see CR 106.3).
pub(super) fn restricted_mana_sources(def: &CardDef) -> Vec<&'static str> {
    let mut sources = Vec::new();
    for face in def.faces {
        let Some(types) = face
            .abilities
            .iter()
            .filter_map(Ability::spends_only_mana_from)
            .reduce(Types::union)
        else {
            continue;
        };
        if types.contains(Types::LAND) {
            continue;
        }
        let count = usize::try_from(face.cost.total(0)).unwrap_or(0);
        if count == 0 {
            continue;
        }
        let needs_other_color = [
            ManaColor::White,
            ManaColor::Blue,
            ManaColor::Black,
            ManaColor::Red,
        ]
        .into_iter()
        .any(|color| face.cost.symbols[color.index()] > 0);
        let source = if types.contains(Types::CREATURE) {
            if needs_other_color {
                names::BIRDS_OF_PARADISE
            } else {
                names::LLANOWAR_ELVES
            }
        } else {
            continue;
        };
        sources.extend(std::iter::repeat_n(source, count));
    }
    without(&sources, def.name)
}
