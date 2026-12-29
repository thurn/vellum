//! The offspring that a rule change gives a spell ([`vellum_card::Governed::GrantOffspring`]), as
//! "Creature spells you cast gain offspring {2} as you cast them." does: the triggered abilities
//! that the spell keeps as the permanent it becomes, one for each paid granted instance.
//!
//! Implements: none. The ability is that of a printed offspring (see CR 702.175a–b).

use crate::card::{Ability, AddedKeyword, Castings, Face, Governed, ManaCost, Words};
use crate::fixed::Full;
use crate::ids::CardId as _;
use crate::layout::Layout;
use crate::state::{Duration, GrantRef, LayerChange, ObjectRef, RuleKind, State};
use crate::table::GameTable;
use vellum_card::GrantIx;

/// Gives the spell `spell` of `face`, which has just become cast for `costs`, one triggered
/// offspring ability for each granted offspring instance that was paid. Each ability lasts after
/// the permanent that gave it has left (see [CR 611.3d]): "If the effect also grants that object
/// an ability that functions only on the battlefield, that ability lasts as long as stated by the
/// effect granting that permission or ability. If no duration is stated, it lasts until the end of
/// the game." So the permanent the spell becomes has each of them (see [CR 400.7b]): "Effects from
/// static abilities that grant an ability to a permanent spell that functions on the battlefield
/// continue to apply to the permanent that spell becomes". A copy of the spell or permanent does
/// not inherit them, as they are not copiable values (see [CR 707.2]).
///
/// Unlike evoke, a face that prints offspring still receives a separate granted ability for each
/// paid granted instance, because multiple instances of offspring trigger independently based on
/// their own payments (see [CR 702.175b]).
///
/// [CR 400.7b]: https://yawgatog.com/resources/magic-rules/#R4007b
/// [CR 611.3d]: https://yawgatog.com/resources/magic-rules/#R6113d
/// [CR 702.175b]: https://yawgatog.com/resources/magic-rules/#R702175b
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
#[inline]
pub(super) fn keep<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    spell: ObjectRef<L>,
    face: &Face,
    costs: Castings,
) -> Result<(), Full> {
    if t.rules_of(RuleKind::GrantOffspring).is_empty() || face.is_instant_or_sorcery() {
        return Ok(());
    }
    if costs.granted_count(face) == 0 {
        return Ok(());
    }
    attach(s, t, spell, face, costs)
}

#[cold]
#[inline(never)]
fn attach<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    spell: ObjectRef<L>,
    face: &Face,
    costs: Castings,
) -> Result<(), Full> {
    let grants = t.keyed_grants();
    let Some(cost) = grants.offspring() else {
        return Ok(());
    };
    let count = grants.keyword_count(costs, face, AddedKeyword::Offspring(cost));
    if count == 0 {
        return Ok(());
    }
    let given = giver::<L>(t, cost).expect("a card of the game gives the offspring that was paid");
    let spell = s.spell(spell).expect("the spell that has just become cast");
    let change = LayerChange::Grant(given.grant, Words::NONE);
    for _ in 0..count {
        s.start_layer_on_spell(given.card, spell, change, Duration::Indefinite)?;
    }
    Ok(())
}

/// The offspring ability listed by a face of the game that gives spells offspring for `cost`.
#[cold]
#[inline(never)]
fn giver<L: Layout>(t: &GameTable, cost: ManaCost) -> Option<GrantRef<L>> {
    (0..t.len()).map(L::Card::from_index).find_map(|card| {
        let def = t.def(card);
        def.face_ixs().zip(def.faces).find_map(|(at, face)| {
            let mut rules = face.abilities.iter().filter_map(Ability::rule);
            if !rules.any(|rule| {
                matches!(rule.what, Governed::GrantOffspring { cost: rule_cost, .. } if rule_cost == cost)
            }) {
                return None;
            }
            let ability = face.grants.iter().position(Ability::is_offspring)?;
            let grant = GrantIx::new(u8::try_from(ability).expect("at most 128 grants per card"));
            Some(GrantRef::on_face(t, card, at, grant))
        })
    })
}
