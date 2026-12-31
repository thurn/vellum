//! Which abilities a permanent has gained and lost, compared with the face it shows.

use vellum_card::{FaceAbility, Modification, Objects};
use vellum_engine::card::{Face, Keywords};
use vellum_engine::protection::Protections;
use vellum_engine::sorting;
use vellum_engine::{GameTable, Layout, Observation, Zone};

use crate::protocol::{AbilityChange, MarkedAbility};

/// The keywords each mark stands for.
const MARKS: [(MarkedAbility, Keywords); 18] = [
    (MarkedAbility::Flying, Keywords::FLYING),
    (MarkedAbility::Reach, Keywords::REACH),
    (MarkedAbility::FirstStrike, Keywords::FIRST_STRIKE),
    (MarkedAbility::DoubleStrike, Keywords::DOUBLE_STRIKE),
    (MarkedAbility::Vigilance, Keywords::VIGILANCE),
    (MarkedAbility::Haste, Keywords::HASTE),
    (
        MarkedAbility::Trample,
        Keywords::TRAMPLE.union(Keywords::TRAMPLE_OVER_PLANESWALKERS),
    ),
    (MarkedAbility::Menace, Keywords::MENACE),
    (MarkedAbility::Lifelink, Keywords::LIFELINK),
    (MarkedAbility::Deathtouch, Keywords::DEATHTOUCH),
    (
        MarkedAbility::Hexproof,
        Keywords::HEXPROOF
            .union(Keywords::HEXPROOF_FROM_WHITE)
            .union(Keywords::HEXPROOF_FROM_BLUE)
            .union(Keywords::HEXPROOF_FROM_BLACK)
            .union(Keywords::HEXPROOF_FROM_RED)
            .union(Keywords::HEXPROOF_FROM_GREEN)
            .union(Keywords::HEXPROOF_FROM_MONOCOLORED)
            .union(Keywords::HEXPROOF_FROM_INSTANTS)
            .union(Keywords::HEXPROOF_FROM_ABILITIES)
            .union(Keywords::HEXPROOF_FROM_MULTICOLORED)
            .union(Keywords::HEXPROOF_FROM_PLANESWALKERS)
            .union(Keywords::HEXPROOF_FROM_ARTIFACTS)
            .union(Keywords::HEXPROOF_FROM_CREATURES)
            .union(Keywords::HEXPROOF_FROM_ENCHANTMENTS),
    ),
    (MarkedAbility::Shroud, Keywords::SHROUD),
    (MarkedAbility::Indestructible, Keywords::INDESTRUCTIBLE),
    (MarkedAbility::Defender, Keywords::DEFENDER),
    (MarkedAbility::Phasing, Keywords::PHASING),
    (
        MarkedAbility::CantBlock,
        Keywords::CANT_BLOCK.union(Keywords::DECAYED),
    ),
    (
        MarkedAbility::Evasion,
        Keywords::SHADOW
            .union(Keywords::FEAR)
            .union(Keywords::INTIMIDATE)
            .union(Keywords::SKULK)
            .union(Keywords::HORSEMANSHIP)
            .union(Keywords::PLAINSWALK)
            .union(Keywords::ISLANDWALK)
            .union(Keywords::SWAMPWALK)
            .union(Keywords::MOUNTAINWALK)
            .union(Keywords::FORESTWALK),
    ),
    (
        MarkedAbility::Other,
        Keywords::BANDING
            .union(Keywords::FLANKING)
            .union(Keywords::INFECT)
            .union(Keywords::WITHER)
            .union(Keywords::UNTARGETABLE_BY_NONGREEN),
    ),
];

/// The abilities the permanent in `slot` has gained and lost: what the layers leave it with
/// ([CR 613.1f]): "Layer 6: Ability-adding effects, keyword counters, ability-removing effects,
/// and effects that say an object can't have an ability are applied", against what its face
/// prints. A copy prints what it copied ([CR 707.2]), and a face-down permanent prints nothing
/// ([CR 708.2a]). A restriction from an Aura, an Equipment or a resolved effect counts as
/// gained too. None off the battlefield or for a phased-out permanent.
///
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
/// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
pub(super) fn of<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Vec<AbilityChange> {
    let object = obs.object(slot);
    if object.zone() != Zone::Battlefield || object.is_phased_out() {
        return Vec::new();
    }
    let face = (!object.face().is_face_down())
        .then(|| obs.card(slot))
        .flatten()
        .map(|card| t.def(card).face(object.face()));
    let printed = face.map_or(Keywords::NONE, |face| face.keywords);
    let derived = obs.derived(slot);
    let has = derived.keywords;
    let restricted = vellum_engine::combat_bans_from_effects(obs.shown(), t, slot);
    let mut changes = Vec::new();
    if has != printed {
        for (ability, keywords) in MARKS {
            let (before, now) = (printed.intersects(keywords), has.intersects(keywords));
            if before != now {
                changes.push(AbilityChange {
                    ability,
                    lost: before,
                });
            }
        }
    }
    let mut gain = |ability| {
        let change = AbilityChange {
            ability,
            lost: false,
        };
        if !changes.contains(&change) {
            changes.push(change);
        }
    };
    if restricted.attack {
        gain(MarkedAbility::CantAttack);
    }
    // MTG Arena badges a decayed creature as unable to block even when its face prints
    // decayed, as a Zombie token does (`E5Hzcz9AWLk` 36:28.0). [CR 702.147a]: "Decayed
    // represents a static ability and a triggered ability."
    //
    // [CR 702.147a]: https://yawgatog.com/resources/magic-rules/#R702147a
    if restricted.block || has.intersects(Keywords::DECAYED) {
        gain(MarkedAbility::CantBlock);
    }
    // A player must see on any turn that the permanent will be gone after its controller's next
    // untap step, so phasing wears its mark even when the face prints it.
    if has.intersects(Keywords::PHASING) {
        gain(MarkedAbility::Phasing);
    }
    // The layer results hold what a permanent has protection from, its own printed protection
    // included, and the table of grants what they have no bit for. Only a permanent that prints
    // none has gained what they say.
    let protected = derived.protection != Protections::NONE
        || obs.shown().protection_rows(t, slot).next().is_some();
    if protected && !face.is_some_and(prints_protection) {
        gain(MarkedAbility::Protection);
    }
    // Ward is a triggered ability rather than a keyword bit
    // ([CR 702.21a](https://yawgatog.com/resources/magic-rules/#R70221a): "Ward is a triggered
    // ability."), so a permanent that does not print ward gains its mark when an effect such as a
    // Royal Role grants it.
    if !face.is_some_and(prints_ward) && has_granted_ward(t, obs, slot) {
        gain(MarkedAbility::Ward);
    }
    sorting::by_key(&mut changes, |change| (change.lost, change.ability));
    changes
}

/// Whether a static ability of `face` gives the permanent itself protection.
fn prints_protection(face: &Face) -> bool {
    (face.abilities.iter())
        .filter_map(vellum_engine::card::Ability::layer)
        .any(|spec| {
            spec.affected == Objects::This
                && (spec.modifications.iter()).any(|m| matches!(m, Modification::AddProtection(_)))
        })
}

/// Whether `face` prints a ward ability of its own.
fn prints_ward(face: &Face) -> bool {
    face.abilities
        .iter()
        .any(|ability| ability.ward_cost().is_some())
}

/// Whether another object grants a ward ability to `slot`.
fn has_granted_ward<L: Layout>(t: &GameTable, obs: Observation<'_, L>, slot: L::Slot) -> bool {
    if obs.granted_ability(slot, 0).is_none() {
        return false;
    }
    (0..=u8::MAX)
        .map_while(|k| obs.granted_ability(slot, k))
        .any(|grant| {
            let (face, index) = grant.printed(t);
            t.def(grant.card)
                .face(face)
                .ability(FaceAbility::Grant(index))
                .ward_cost()
                .is_some()
        })
}
