//! The least value X may take when a spell is cast.
//!
//! Implements: none. Reads the casting options its parent module's rules choose (see CR 107.3).

use vellum_card::Types;

use crate::card::{Ability, CastingOption, Castings, Face, KeyedGrant, KeyedGrants};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether X is announced for this cast, and the least value it may take.
///
/// [CR 107.3b](https://yawgatog.com/resources/magic-rules/#R1073b): an effect that lets a
/// player cast a spell "while paying neither its mana cost nor an alternative cost that
/// includes X, then the only legal choice for X is 0."
///
/// An additional cost with {X}, as in "As an additional cost to cast this spell, waterbend
/// {X}" and "pay X life", has X announced however the spell is cast (see CR 601.2b): "If the spell has a variable
/// cost that will be paid as it's being cast (such as an {X} in its mana cost; see rule 107.3),
/// the player announces the value of that variable."
#[inline]
pub(crate) fn x_range_start(
    face: &Face,
    costs: Castings,
    grants: &KeyedGrants,
    free: bool,
) -> Option<u8> {
    // Most casts choose no casting option and have no additional cost.
    if costs.is_empty() && face.additional_cost.is_empty() {
        if face.cost.x == 0 {
            return chooses_number(face).then_some(0);
        }
        // An X that the spell's text defines has that value without its mana cost being paid too.
        return (!free || face.defined_x().is_some()).then(|| spell_least_x(face, costs));
    }
    let start = x_range_with_costs(face, costs, grants, free);
    if face.cost.x > 0 {
        start.map(|start| start.max(spell_least_x(face, costs)))
    } else {
        start
    }
}

/// The least X the spell's own text allows: 1 where it says "X can't be 0"
/// ([`Ability::x_not_zero`]), and otherwise 0. A cast that announces no X for such a spell can't
/// be made, since [CR 107.3b](https://yawgatog.com/resources/magic-rules/#R1073b) leaves 0 as
/// "the only legal choice for X".
pub(crate) fn spell_least_x(face: &Face, costs: Castings) -> u8 {
    face.spell_ability_with(costs).map_or(0, Ability::least_x)
}

/// The least X of a cost that an effect lets the caster pay. For a suspend cost, 1 where the card says
/// "Suspend X—[cost]. X can't be 0.", which is about that X whoever pays it. For a blitz that is given
/// to spells with some mana value or greater, the X that reaches it. Otherwise 0.
fn given_least_x(face: &Face, costs: Castings, grants: &KeyedGrants) -> u8 {
    let grant = (costs.granted_keyed()).and_then(|number| grants.get(number));
    if grant == Some(KeyedGrant::SUSPEND) {
        face.suspend_least_x()
    } else {
        grant.map_or(0, |grant| grant.least_x(face.cost))
    }
}

/// [`x_range_start`] for a cast with casting options or an additional cost.
#[inline(never)]
fn x_range_with_costs(
    face: &Face,
    costs: Castings,
    grants: &KeyedGrants,
    free: bool,
) -> Option<u8> {
    // [CR 107.3b](https://yawgatog.com/resources/magic-rules/#R1073b): "If a player is casting a
    // spell that has an {X} in its mana cost" and pays neither that cost nor an alternative one
    // that includes X, "then the only legal choice for X is 0." So no X is announced for the
    // additional cost that takes it, either.
    if !face.additional_cost.is_empty() && additional_x(face) && !(free && face.cost.x > 0)
        || face.cost.x == 0 && chooses_number(face)
        // An X that the spell's text defines has that value whatever is paid for it.
        || face.defined_x().is_some()
    {
        return Some(0);
    }
    if costs.is_empty() {
        return (face.cost.x > 0 && !free).then_some(0);
    }
    // An alternative cost is paid rather than the mana cost, whose X is then not announced. Few
    // faces have an X, so the options are read for one only then.
    let in_mana_cost =
        face.cost.x > 0 && !free && !costs.paid(face, grants).any(CastingOption::is_alternative);
    let mut min = None;
    for o in costs.paid(face, grants) {
        let has_x = o.cost().x > 0
            || o.parts().iter().any(|part| {
                part.moves_x_objects()
                    || matches!(
                        part,
                        crate::card::CostPart::Chosen(
                            crate::card::CostAction::RemoveCounter(_),
                            crate::card::Chosen {
                                measure: crate::card::Measure::ExactlyX,
                                ..
                            }
                        )
                    )
            });
        if has_x {
            let least = match o {
                CastingOption::Kicker { min_x, .. }
                | CastingOption::FlashbackMinX { min_x, .. } => min_x,
                CastingOption::Offspring(_)
                | CastingOption::StickerKicker(_)
                | CastingOption::Replicate { .. }
                | CastingOption::ReducingSacrifice { .. }
                | CastingOption::OptionalSacrificeMany { .. }
                | CastingOption::ReducingExileFromHand { .. }
                | CastingOption::ReducingExileFromGraveyard { .. }
                | CastingOption::ReducingTap { .. }
                | CastingOption::Assist
                | CastingOption::RemoveCountersForReduction { .. }
                | CastingOption::Impending { .. }
                | CastingOption::Awaken { .. }
                | CastingOption::Rewritten { .. }
                | CastingOption::Evoke { .. }
                | CastingOption::Dash(_)
                | CastingOption::Warp { .. }
                | CastingOption::Alternative { .. }
                | CastingOption::AlternativeAsInstant { .. }
                | CastingOption::AlternativeFrom { .. }
                | CastingOption::Escape { .. }
                | CastingOption::Flashback { .. }
                | CastingOption::Mutate { .. }
                | CastingOption::Morph(_)
                | CastingOption::Megamorph(_)
                | CastingOption::Disguise(_)
                | CastingOption::DisguiseReduced { .. }
                | CastingOption::Fuse
                | CastingOption::Prototype { .. }
                | CastingOption::Miracle(_)
                | CastingOption::Madness(_)
                | CastingOption::MadnessPaying { .. }
                | CastingOption::Foretell(_)
                | CastingOption::Blitz { .. }
                | CastingOption::Reduced { .. }
                | CastingOption::Bestow { .. }
                | CastingOption::Disturb(_)
                | CastingOption::MoreThanMeetsTheEye(_)
                | CastingOption::FromExile
                | CastingOption::Retrace
                | CastingOption::FromGraveyard { .. }
                | CastingOption::FromGraveyardExiled { .. }
                | CastingOption::FromGraveyardAlt { .. }
                | CastingOption::FromGraveyardAltExiled { .. }
                | CastingOption::Bargain
                | CastingOption::Gift
                | CastingOption::Casualty(_)
                | CastingOption::CasualtyX { .. }
                | CastingOption::Conspire
                | CastingOption::Evidence(_)
                | CastingOption::Teamwork(_)
                | CastingOption::TeamworkFlash(_)
                | CastingOption::Additional { .. }
                | CastingOption::AdditionalForFlash { .. }
                | CastingOption::FlashUntilCleanup
                | CastingOption::Buyback(_)
                | CastingOption::BuybackParts { .. }
                | CastingOption::Entwine { .. }
                | CastingOption::Multikicker(_)
                | CastingOption::Repeated(_)
                | CastingOption::Squad(_)
                | CastingOption::SquadCost(_)
                | CastingOption::Keyed { .. }
                | CastingOption::KeyedParts { .. }
                | CastingOption::Aftermath => 0,
            };
            min = Some(min.map_or(least, |m: u8| m.max(least)));
        }
    }
    if in_mana_cost {
        min = Some(min.unwrap_or(0));
    }
    min.map(|min| min.max(given_least_x(face, costs, grants)))
}

/// Whether `player` may announce `x` for the spell of the card in `slot`, cast as `face`, under
/// the face's own limit on it ([`vellum_card::Governed::SpellXAtMost`]), or as the value its text
/// gives X ([`super::defined_x`]). Both are read only
/// as X is chosen (see CR 601.2b): "the player announces the value of that variable."
#[inline]
pub(crate) fn within_x_max<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: Option<L::Slot>,
    face: &Face,
    costs: Castings,
    x: u64,
) -> Result<bool, Full> {
    if (!face.additional_cost.is_empty() || !costs.is_empty())
        && let Some(slot) = slot
        && !crate::casting::parts::x_objects_fit(s, t, player, slot, face, costs, x)
    {
        return Ok(false);
    }
    // No more than one mana of each color may be spent on this X.
    if x > super::restricted_x::COLORS.into() && face.spends_one_of_each_color_on_x(costs) {
        return Ok(false);
    }
    // The permission its caster chose to cast it from a graveyard under may accept only some values.
    if t.can(crate::table::Capability::CastsFromGraveyard)
        && let Some(slot) = slot
        && !s.offer_allows_x(s.object_ref(slot), x)
    {
        return Ok(false);
    }
    if let Some(slot) = slot
        && let Some(values) = super::defined_x::values(s, t, player, slot, face)?
    {
        return Ok(values.contains(&x));
    }
    let (Some(max), Some(slot)) = (face.max_x(), slot) else {
        return Ok(true);
    };
    Ok(x <= u64::from(crate::interpret::amount_for(s, t, slot, player, *max)?))
}

/// Whether the spell has its caster announce an X that no cost of it holds: "As an additional
/// cost to cast this spell, choose a number between 0 and 5" (see CR 601.2b), written as a limit
/// on X ([`vellum_card::Governed::SpellXAtMost`]) on a face with no {X}. The number is chosen
/// even when the spell is cast without paying its mana cost. Only an instant or sorcery with a
/// spell ability beside the limit says this, so other faces are not searched.
#[inline]
fn chooses_number(face: &Face) -> bool {
    face.abilities.len() > 1
        && (face.types.contains(Types::INSTANT) || face.types.contains(Types::SORCERY))
        && face.max_x().is_some()
}

/// Whether `face`'s additional cost has an X: a waterbend cost's {X}
/// ([`crate::card::CostPart::spell_waterbend`]), "pay X life", "discard X cards", "sacrifice X
/// creatures", "return X Swamps", "exile X cards from your graveyard" or "blight X".
#[cold]
#[inline(never)]
fn additional_x(face: &Face) -> bool {
    face.additional_cost.iter().any(|part| {
        matches!(part, crate::card::CostPart::LifeX)
            || part.bounds_x()
            || part.spell_waterbend().is_some_and(|cost| cost.mana.x > 0)
    })
}
