//! The evoke that a rule change gives a spell ([`vellum_card::Governed::GrantEvoke`]), as "Elemental
//! permanent spells you cast from your hand gain evoke {4} as you cast them." does: the triggered
//! ability that the spell keeps as the permanent it becomes. Its cost is offered with the other
//! costs that rule changes give ([`super::legal::granted`]).
//!
//! Implements: none. The ability is that of a printed evoke (see CR 702.74a).

use crate::card::{Ability, Castings, Face, GrantedKeyword, Words};
use crate::fixed::Full;
use crate::ids::CardId as _;
use crate::layout::Layout;
use crate::state::{Duration, GrantRef, LayerChange, ObjectRef, State};
use crate::table::GameTable;
use vellum_card::{GrantIx, KeyedGrant};

/// Gives the spell `spell` of `face`, which has just become cast for `costs`, the triggered ability
/// of the evoke it was cast for, if a rule change gave it that evoke. The ability lasts after the
/// permanent that gave it has left (see [CR 611.3d]): "If the effect also grants that object an
/// ability that functions only on the battlefield, that ability lasts as long as stated by the effect
/// granting that permission or ability. If no duration is stated, it lasts until the end of the
/// game." So the permanent the spell becomes has it (see [CR 400.7b]): "Effects from static
/// abilities that grant an ability to a permanent spell that functions on the battlefield continue
/// to apply to the permanent that spell becomes". A copy of the spell does not, as this is no
/// copiable value of it (see CR 707.2).
///
/// A face that prints evoke has the ability already, which asks only whether an evoke cost was paid,
/// so it is given no second one.
///
/// [CR 400.7b]: https://yawgatog.com/resources/magic-rules/#R4007b
/// [CR 611.3d]: https://yawgatog.com/resources/magic-rules/#R6113d
pub(super) fn keep<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    spell: ObjectRef<L>,
    face: &Face,
    costs: Castings,
) -> Result<(), Full> {
    let paid = (costs.granted_keyed())
        .and_then(|number| t.keyed_grants().get(number))
        .filter(|grant| grant.keyword == GrantedKeyword::Evoke);
    let Some(paid) = paid else {
        return Ok(());
    };
    if face.abilities.iter().any(Ability::is_evoke) {
        return Ok(());
    }
    let given = giver::<L>(t, paid).expect("a card of the game gives the evoke that was paid");
    let spell = s.spell(spell).expect("the spell that has just become cast");
    let change = LayerChange::Grant(given.grant, Words::NONE);
    s.start_layer_on_spell(given.card, spell, change, Duration::Indefinite)
}

/// The evoke ability listed by a face of the game that gives spells the evoke `paid`. Which of two
/// such cards it is changes nothing, as the ability is the same.
#[cold]
#[inline(never)]
fn giver<L: Layout>(t: &GameTable, paid: KeyedGrant) -> Option<GrantRef<L>> {
    (0..t.len()).map(L::Card::from_index).find_map(|card| {
        let def = t.def(card);
        def.face_ixs().zip(def.faces).find_map(|(at, face)| {
            let mut rules = face.abilities.iter().filter_map(Ability::rule);
            if !rules.any(|rule| rule.what.keyed_grant() == Some(paid)) {
                return None;
            }
            let ability = face.grants.iter().position(Ability::is_evoke)?;
            let grant = GrantIx::new(u8::try_from(ability).expect("at most 128 grants per card"));
            Some(GrantRef::on_face(t, card, at, grant))
        })
    })
}
