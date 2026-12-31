//! Whether an object has unearth ([`Filter::HasUnearth`](vellum_card::Filter::HasUnearth)), level
//! up ([`Filter::HasLevelUp`](vellum_card::Filter::HasLevelUp)), modular
//! ([`Filter::HasModular`](vellum_card::Filter::HasModular)), fading
//! ([`Filter::HasFading`](vellum_card::Filter::HasFading)), cumulative upkeep
//! ([`Filter::HasCumulativeUpkeep`](vellum_card::Filter::HasCumulativeUpkeep)) or a partner ability
//! ([`Filter::CommanderKeyword`](vellum_card::Filter::CommanderKeyword)) among the abilities it has
//! now.
//!
//! Implements: none. `vellum_rules` activates or applies each of these abilities.

use vellum_card::ability::CounterKeyword;
use vellum_card::{Ability, CommanderKeyword, Face};

use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether the object in `slot` has an ability that `is` accepts: a permanent's after the layers, a
/// card's with those effects give it where it is. A card exiled face down has none (see CR 406.3a).
/// Out of line: only a game with a card that asks comes here.
#[cold]
#[inline(never)]
fn has<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    is: &dyn Fn(&Ability) -> bool,
) -> bool {
    let object = s.object(slot);
    (object.on_battlefield() || !object.face().is_face_down())
        && (s.abilities(t, slot).any(|(_, a)| is(a))
            || (s.card_grants(t, slot)).any(|given| is(given.ability(t))))
}

fn is_unearth(ability: &Ability) -> bool {
    ability.unearth_exile_index().is_some()
}

pub(super) fn has_unearth<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    has(s, t, slot, &is_unearth)
}

/// See [CR 702.87a]: "“Level up [cost]” means “[Cost]: Put a level counter on this permanent.
/// Activate only as a sorcery.”" The level symbols of a leveler are other abilities, so a creature
/// given one of those alone has no level up.
///
/// [CR 702.87a]: https://yawgatog.com/resources/magic-rules/#R70287a
pub(super) fn has_level_up<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    has(s, t, slot, &Ability::is_level_up)
}

/// Either of the two abilities that modular stands for, so that "Modular—Sunburst", whose counters
/// another replacement effect puts, is one by its trigger.
fn is_modular(ability: &Ability) -> bool {
    ability.is_modular_dies() || ability.modular_count().is_some()
}

pub(super) fn has_modular<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    has(s, t, slot, &is_modular)
}

/// Whether the object in `slot` has the counter keyword `keyword`, such as vanishing with or without
/// a number, among the abilities it has now ([`Ability::is_counter_keyword`]).
pub fn has_counter_keyword<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    keyword: CounterKeyword,
) -> bool {
    has(s, t, slot, &|ability| ability.is_counter_keyword(keyword))
}

/// Whether the object in `slot` has exactly the partner ability `keyword` (see [CR 702.124f]):
/// "Different partner abilities are distinct from one another".
///
/// [CR 702.124f]: https://yawgatog.com/resources/magic-rules/#R702124f
pub(super) fn has_commander_keyword<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    keyword: CommanderKeyword,
) -> bool {
    has(s, t, slot, &|a| a.commander_keyword_of() == Some(keyword))
}

/// Whether the permanent in `slot` has "partner" or "partner with" (see CR 702.124a).
pub(super) fn has_partner<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    has(s, t, slot, &is_partner)
}

fn is_partner(ability: &Ability) -> bool {
    matches!(
        ability.commander_keyword_of(),
        Some(CommanderKeyword::Partner | CommanderKeyword::PartnerWith(_))
    )
}

/// Whether `face` prints "partner" or "partner with".
pub(super) fn prints_partner(face: &Face) -> bool {
    face.abilities.iter().any(is_partner)
}

/// Whether `face` prints the partner ability `keyword`.
pub fn prints_commander_keyword(face: &Face, keyword: CommanderKeyword) -> bool {
    (face.abilities.iter()).any(|a| a.commander_keyword_of() == Some(keyword))
}

/// See [CR 702.24a]: "Cumulative upkeep is a triggered ability that imposes an increasing cost on a
/// permanent."
///
/// [CR 702.24a]: https://yawgatog.com/resources/magic-rules/#R70224a
pub(super) fn has_cumulative_upkeep<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    has(s, t, slot, &Ability::is_cumulative_upkeep)
}

/// Whether `face` prints cumulative upkeep, whatever its cost.
pub fn prints_cumulative_upkeep(face: &Face) -> bool {
    face.abilities.iter().any(Ability::is_cumulative_upkeep)
}

/// Whether `face` prints the counter keyword `keyword`, such as fading.
pub fn prints_counter_keyword(face: &Face, keyword: CounterKeyword) -> bool {
    (face.abilities.iter()).any(|ability| ability.is_counter_keyword(keyword))
}

/// Whether `face` prints modular.
pub fn prints_modular(face: &Face) -> bool {
    face.abilities.iter().any(is_modular)
}

/// Whether `face` prints an unearth ability.
pub(super) fn prints_unearth(face: &Face) -> bool {
    face.abilities.iter().any(is_unearth)
}

/// Whether `face` prints a level up ability.
pub fn prints_level_up(face: &Face) -> bool {
    face.abilities.iter().any(Ability::is_level_up)
}
