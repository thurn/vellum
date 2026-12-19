//! Witnesses for the modifications of a resolving `Effect::Modify`, which the mutation check
//! changes one at a time (`modify_neighbours` in `crate::mutation`).

use vellum_card::{CounterKind, Modification};
use vellum_engine::card::{Behavior, CardDef, Effect};
use vellum_scenario::Permanent;

use super::Witness;
use crate::{names, props};

/// A 5/5 of player 1's, Gurmag Angler, whose delve does nothing on the battlefield, for a
/// modification that lowers toughness by `lowered`, with enough +1/+1 counters that it
/// survives the modification lowered by one more. The creatures of the starting positions have
/// toughness 1 or 2, so they die under "-3/-3" and under each of its neighbours, "-4/-3" and
/// "-3/-2" alike, and their final positions are the same. This one survives each of them with
/// a different power and toughness. For a card that sacrifices a creature as it is cast, as a
/// kicker may ask, player 0 has one to sacrifice, so the modification of the kicked spell meets
/// the large creature too.
const OWN_CREATURE: &[Permanent] = &[Permanent::new(props::THIEF.card)];

fn large_creature(lowered: u8, sacrifice: bool) -> &'static Witness {
    let counters = (lowered + 2).saturating_sub(5);
    let words = format!("with a large creature against -{lowered} toughness");
    Box::leak(Box::new(Witness {
        words: Box::leak(words.into_boxed_str()),
        mine: if sacrifice { OWN_CREATURE } else { &[] },
        theirs: Vec::leak(vec![
            Permanent::new(names::GURMAG_ANGLER).counters(CounterKind::PlusOne, counters),
        ]),
        hand: &[],
        theirs_graveyard: &[],
        mine_graveyard: &[],
        mine_library: &[],
        prelude: &[],
    }))
}

/// Enchanted Evening on player 0's battlefield, beside a 5/5 that can crew any Vehicle in the
/// opening, "All permanents are enchantments in addition to
/// their other types", for a modification that adds or removes card types. The mutation check
/// replaces it with one that sets them ([CR 205.1a]), and a Vehicle that "becomes an artifact
/// creature" is an artifact creature either way unless it has another card type. Under
/// Enchanted Evening it keeps that type only where the types are added.
///
/// [CR 205.1a]: https://yawgatog.com/resources/magic-rules/#R2051a
const ANOTHER_CARD_TYPE: Witness = Witness {
    words: "with every permanent an enchantment",
    mine: &[
        Permanent::new(names::ENCHANTED_EVENING),
        Permanent::new(names::GURMAG_ANGLER),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// The witnesses for the modifications of `def`'s resolving `Effect::Modify` instructions.
pub(super) fn modification_witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let (another_type, lowered) = (std::cell::Cell::new(false), std::cell::Cell::new(0u8));
    let bodies = def
        .faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .filter_map(|a| match a.body() {
            Behavior::Data(effect) => Some(effect),
            Behavior::Custom(_) => None,
        });
    for effect in bodies {
        effect.any(&|e| {
            if let Effect::Modify { modifications, .. } = e {
                for modification in *modifications {
                    match modification {
                        Modification::ModifyPt(_, toughness) if *toughness < 0 => {
                            lowered.set(lowered.get().max(toughness.unsigned_abs()));
                        }
                        Modification::AddTypes(_) | Modification::RemoveTypes(_) => {
                            another_type.set(true);
                        }
                        _ => {}
                    }
                }
            }
            false
        });
    }
    let mut found = Vec::new();
    if lowered.get() > 0 {
        found.push(large_creature(
            lowered.get(),
            super::own::sacrifices_a_creature_to_cast(def),
        ));
    }
    if another_type.get() {
        found.push(&ANOTHER_CARD_TYPE);
    }
    found
}
