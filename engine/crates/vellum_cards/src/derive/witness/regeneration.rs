//! The witnesses for a destroy effect's "can't be regenerated", and the positions that use a
//! regeneration shield after an ability makes one.

use std::cell::RefCell;

use vellum_card::{CostPart, Filter, Seat, Zone};
use vellum_engine::card::{CardDef, Condition, Effect, FaceIx, Objects};
use vellum_scenario::{P0, P1, Permanent};
use vellum_scenario_types::{ME, Resolve};

use super::Witness;
use crate::derive::position::partners::{candidate, matches, printed};
use crate::derive::position::{Place, start, with_filter_partners};
use crate::{CARDS, names, props};

/// `Effect::Destroy`'s `regeneration`: regeneration shields from Death Ward on permanents a
/// destroy effect may take, so that "can't be regenerated" changes what it destroys. With
/// `Regeneration::Allowed` a shield applies and the permanent stays; with `Forbidden` it is
/// destroyed ([CR 701.19c]): "they cause regeneration shields to not be applied."
///
/// A destroy effect's filter decides which of them it can take, so the shields go where the
/// common filters reach: player 0's Dryad Arbor, a creature that is also a land; and two of
/// player 1's, Ornithopter, a colorless artifact creature with flying and mana value 0, and
/// Juggernaut, an artifact creature with power 5. A shield on player 0's creature alone never
/// meets "target creature an opponent controls", "target creature with flying", "target
/// creature with power 4 or greater" or "target artifact".
///
/// [CR 701.19c]: https://yawgatog.com/resources/magic-rules/#R70119c
pub(super) const REGENERATION_SHIELDS: Witness = Witness {
    words: "with regeneration shields",
    mine: &[
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::DRYAD_ARBOR),
    ],
    theirs: &[
        Permanent::new(names::ORNITHOPTER),
        Permanent::new(names::JUGGERNAUT),
    ],
    hand: &[
        props::REGENERATION.card,
        props::REGENERATION.card,
        props::REGENERATION.card,
    ],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[
        ME.casts(props::REGENERATION.card),
        ME.targets(names::DRYAD_ARBOR),
        Resolve,
        ME.casts(props::REGENERATION.card),
        ME.targets(names::ORNITHOPTER),
        Resolve,
        ME.casts(props::REGENERATION.card),
        ME.targets(names::JUGGERNAUT),
        Resolve,
    ],
};

/// Four Plains, Ornithopter and Day of Judgment for player 0, who casts it once a regeneration ability of the
/// card has resolved. A shield on a permanent leaves nothing in the snapshot until it is used:
/// "The next time [it] would be destroyed this turn, instead remove all damage marked on it and
/// tap it" ([CR 701.19a]). Destroying every creature uses the shield, so the creature it
/// protects stays, tapped, while every other creature dies. A definition that shields another
/// object (`Objects::AttachedTo` for `Objects::This`, the source for a target) ends with a
/// different creature on the battlefield. Ornithopter, an artifact creature, is a target that
/// both "target artifact" and "target creature" can take and Day of Judgment destroys.
///
/// [CR 701.19a]: https://yawgatog.com/resources/magic-rules/#R70119a
pub(super) const DESTROY_ALL_CREATURES: Witness = Witness {
    words: "then destroy all creatures",
    mine: &[
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::ORNITHOPTER),
    ],
    theirs: &[],
    hand: &[names::DAY_OF_JUDGMENT],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// The permanents of [`REGENERATION_SHIELDS`] with their controllers.
fn shielded() -> impl Iterator<Item = (Seat, Permanent)> {
    let mine = REGENERATION_SHIELDS.mine.iter().map(|&p| (P0, p));
    mine.chain(REGENERATION_SHIELDS.theirs.iter().map(|&p| (P1, p)))
        .filter(|(_, p)| p.card != names::PLAINS)
}

/// The filter of each object a destroy instruction of `def` may take, its target's or its
/// group's, and whether the ability's cost has its controller choose a permanent ("Sacrifice a
/// Goblin"), which only the positions with filter partners supply.
fn destroyed_filters(def: &CardDef) -> Vec<(Filter, bool)> {
    let found = RefCell::new(Vec::new());
    let abilities = def
        .faces
        .iter()
        .flat_map(|f| f.abilities.iter().chain(f.grants));
    for ability in abilities {
        let chooses = (ability.cost().parts().iter()).any(|p| matches!(p, CostPart::Chosen(..)));
        for (effect, targets) in crate::derive::instructions(ability) {
            effect.any(&|e| {
                let filter = match e {
                    Effect::Destroy {
                        objects: Objects::Target(spec),
                        ..
                    } => targets.get(spec.index()).map(|t| t.filter),
                    // A spell can target any permanent but check its color at resolution.
                    Effect::If {
                        condition: Condition::Is(Objects::Target(spec), filter),
                        then:
                            Effect::Destroy {
                                objects: Objects::Target(destroyed),
                                ..
                            },
                        ..
                    } if spec == destroyed && targets[spec.index()].filter == Filter::Any => {
                        Some(*filter)
                    }
                    Effect::Destroy {
                        objects: Objects::All { filter, .. },
                        ..
                    } => Some(*filter),
                    _ => None,
                };
                let mut found = found.borrow_mut();
                if let Some(filter) = filter.filter(|&f| !found.contains(&(f, chooses))) {
                    found.push((filter, chooses));
                }
                false
            });
        }
    }
    found.into_inner()
}

/// For each object a destroy instruction of `def` may take that no permanent of
/// [`REGENERATION_SHIELDS`] is, as an Equipment, an enchantment, a land or a tapped creature: a
/// permanent the filter accepts, which player 0 shields with Reknit, "Regenerate target
/// permanent". Then "can't be regenerated" changes whether its actual target or group member
/// stays, in either direction: a mutant that forbids regeneration destroys it, and one that
/// allows it keeps it. An ability whose cost chooses a permanent gets one even where those
/// permanents are, since its witness position lacks what pays that cost.
pub(super) fn target_shields(def: &'static CardDef) -> Vec<&'static Witness> {
    let accepts = |filter: Filter, seat: Seat, permanent: Permanent| {
        CARDS.get(permanent.card).is_some_and(|card| {
            let face = card.face(FaceIx::FRONT);
            matches(filter, seat, &|part| {
                printed(part, permanent, face, Zone::Battlefield)
            }) == Some(true)
        })
    };
    let present: Vec<&str> = (Place::of(def).into_iter())
        .flat_map(|place| {
            let base = start(def, place, None);
            let partners = with_filter_partners(def, place, &base).unwrap_or(base);
            (partners.setup.players.into_iter())
                .flat_map(|player| player.permanents.iter().map(|p| p.card))
                .collect::<Vec<_>>()
        })
        .chain(SHIELD_MANA.iter().map(|p| p.card))
        .collect();
    let mut out = Vec::new();
    for (filter, chooses) in destroyed_filters(def) {
        if !chooses && shielded().any(|(seat, p)| accepts(filter, seat, p)) {
            continue;
        }
        // Reknit and the destroy effect can only name a permanent no other permanent shares a
        // name with, such as a basic land paying for spells.
        let used =
            |name: &str| name == def.name || name == names::REKNIT || present.contains(&name);
        // Prefer shielding the noncreature artifact already on the battlefield.
        // Another artifact can introduce an ability that changes the opening.
        let artifact = Permanent::new(props::ARTIFACT.card);
        let (seat, permanent, added) = if def.name != artifact.card && accepts(filter, P1, artifact)
        {
            (P1, artifact, &[][..])
        } else if let Some((seat, permanent)) = candidate(def, filter, &used) {
            (seat, permanent, leak(vec![permanent]))
        } else {
            continue;
        };
        let (mine, theirs): (&'static [Permanent], &'static [Permanent]) = if seat == P0 {
            (leak([SHIELD_MANA, added].concat()), &[])
        } else {
            (SHIELD_MANA, added)
        };
        let prelude = Vec::leak(vec![
            ME.casts(names::REKNIT),
            ME.targets(permanent.card),
            Resolve,
        ]);
        out.push(&*Box::leak(Box::new(Witness {
            // The permanent is chosen from every card there is, so a new card can change it.
            // Naming it would rename the scenario.
            words: "with a regeneration shield on a filter partner",
            mine,
            theirs,
            hand: &[names::REKNIT],
            theirs_graveyard: &[],
            mine_graveyard: &[],
            mine_library: &[],
            prelude,
        })));
    }
    out
}

/// What pays for Reknit, {1}{G/W}.
const SHIELD_MANA: &[Permanent] = &[Permanent::new(names::FOREST), Permanent::new(names::FOREST)];

fn leak(permanents: Vec<Permanent>) -> &'static [Permanent] {
    Vec::leak(permanents)
}
