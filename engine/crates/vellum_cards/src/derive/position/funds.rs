//! The mana sources a generated scenario needs beyond the usual lands, so that its card's costs
//! can be paid.

use vellum_card::{Ability, CardDef, CastingOption, Face, FaceIx, ManaColor, ManaCost, Zone};

use super::{LANDS, Place, without};
use crate::names;

/// Supplement the base lands for the card's colored costs: a Mountain for each {R} and a Forest
/// for each {G}, and the Plains, Islands or Swamps that a cost needs beyond those in [`LANDS`],
/// as Doomsday's {B}{B}{B} needs a third Swamp. Battlefield openings also need to pay the
/// visible face's activation costs, with a snow-covered land for each {S}.
pub(super) fn more_lands(def: &'static CardDef, place: Place) -> Vec<&'static str> {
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
            symbols(face.cost) + kicker + most_mode_mana(face, symbols)
        });
        printed
            .chain(escape.map(|cost| u16::from(cost.symbols[color.index()])))
            .chain(
                abilities
                    .iter()
                    .filter(|ability| ability.zones().contains(Zone::Battlefield))
                    .map(|ability| u16::from(ability.cost().mana.symbols[color.index()])),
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
        .unwrap_or(0);
    lands.extend(vec![names::SNOW_COVERED_ISLAND; snow]);
    let total = def
        .faces
        .iter()
        .filter_map(|face| {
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
            (extra != 0)
                .then(|| usize::try_from(face.cost.total(0)).unwrap_or(0) + usize::from(extra))
        })
        .max()
        .unwrap_or(0);
    lands.extend(std::iter::repeat_n(
        names::PLAINS,
        total.saturating_sub(LANDS.len() + lands.len()),
    ));
    without(&lands, def.name)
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
