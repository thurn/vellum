//! Casts from a graveyard for a keyword that a rule change gives the cards there, as "Creature cards
//! in your graveyard have sneak {3}{B}. You may cast creature spells from your graveyard using their
//! sneak abilities." says ([`vellum_card::Governed::GraveyardKeyed`]).
//!
//! The rule change is a permission for the keyword's costs alone, the one it gives and any the card
//! prints (see [CR 601.3]): "A player can begin to cast a spell only if a rule or effect allows that
//! player to cast it". Such a cast relies on this permission and on no other, so it uses up no
//! permission for one spell each turn, and nothing that another permission says of its spells is said
//! of it. When the keyword's cost may be paid is the keyword's own (`casting::legal::window`).
//!
//! [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
//!
//! Implements: none. Finds the permission for the casts that sneak's window offers (see CR 702.190a).

use vellum_card::{Castings, CostKeyword, Face, Governed, Types, Words};

use crate::bitboard::Bitboard;
use crate::continuous::rule_change;
use crate::filter::Evaluate as _;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State, Zone};
use crate::table::GameTable;

/// The keyword that each such rule change in force for `player` gives the card in `slot` of their
/// graveyard, with the number of its cost among the game's ([`GameTable::keyed_grants`]), where the
/// card may be cast from there as `face`. The card must be one that the filter accepts as it lies
/// there, with its front face alone (see CR 712.8a), and the spell another. A land creature card has the
/// keyword too, but a land is never cast (see CR 305.9).
fn given<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> impl Iterator<Item = (CostKeyword, u8)> {
    let there = !t.rules_of(RuleKind::GraveyardKeyed).is_empty()
        && s.object(slot).zone() == Zone::Graveyard
        && !face.types.intersects(Types::LAND)
        && rule_change::plays_as_held(s, t, player, slot);
    let rules = there.then(|| rule_change::permissions(s, t, player, RuleKind::GraveyardKeyed));
    rules
        .into_iter()
        .flat_map(|rules| rules.iter().collect::<Vec<_>>())
        .filter_map(move |id| {
            let what = t.rule(id).what;
            let Governed::GraveyardKeyed { cards, keyword, .. } = what else {
                unreachable!("a rule of kind GraveyardKeyed");
            };
            let accepted = cards.matches(s, t, slot, player, &Words::NONE)
                && rule_change::accepts_cast(s, t, player, slot, cards, face, 0);
            let grant = what.keyed_grant().filter(|_| accepted)?;
            let (number, _) = t.keyed_grants().iter().find(|&(_, given)| given == grant)?;
            Some((keyword, number))
        })
}

/// The numbers of the keyword costs that `player` may cast the card in `slot` as `face` for because a
/// rule change gives them to it in the graveyard ([`Castings::with_keyed`]), each once.
#[cold]
#[inline(never)]
pub(in crate::casting) fn numbers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> Vec<u8> {
    let mut numbers: Vec<u8> = given(s, t, player, slot, face).map(|(_, n)| n).collect();
    numbers.sort_unstable();
    numbers.dedup();
    numbers
}

/// Whether casting the card in `slot` as `face` for `costs` is one that such a rule change permits:
/// the cast pays its keyword's cost, given or printed. One test in a game with no such rule.
#[inline]
pub(in crate::casting) fn pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> bool {
    !t.rules_of(RuleKind::GraveyardKeyed).is_empty() && pays_given(s, t, player, slot, face, costs)
}

#[cold]
#[inline(never)]
fn pays_given<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> bool {
    given(s, t, player, slot, face).any(|(keyword, _)| {
        (costs.paid(face, t.keyed_grants())).any(|option| option.cost_keyword() == Some(keyword))
    })
}

/// The cards in graveyards that `player` may cast so in the keyword's window, whatever each costs.
/// Which faces of them are accepted is checked as each is offered.
#[cold]
#[inline(never)]
pub(in crate::casting) fn sources<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    let in_force = rule_change::permissions(s, t, player, RuleKind::GraveyardKeyed);
    if in_force.is_empty() {
        return Bitboard::EMPTY;
    }
    rule_change::graveyard_to_play(s, t, player).filter(|slot| {
        in_force.iter().any(|id| {
            matches!(t.rule(id).what, Governed::GraveyardKeyed { cards, .. }
                if cards.matches(s, t, slot, player, &Words::NONE)
                    && !s.types(t, slot).intersects(Types::LAND))
        })
    })
}
