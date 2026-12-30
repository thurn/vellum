//! The blitz that a rule change gives a spell ([`vellum_card::Governed::GrantBlitzAtManaCost`]), as
//! "Each creature spell you cast with mana value 4 or greater has blitz." does: the haste and the
//! triggered ability that the spell keeps as the permanent it becomes. Its cost is offered with the
//! other costs that rule changes give ([`super::legal::granted`]), and its delayed sacrifice is
//! created as the spell resolves (`stack::resolve::cast_memories`).
//!
//! Implements: none. The abilities are those of a printed blitz (see CR 702.152a).

use crate::card::{Ability, Castings, Keywords, Words};
use crate::fixed::Full;
use crate::ids::CardId as _;
use crate::layout::Layout;
use crate::state::{Duration, GrantRef, LayerChange, ObjectRef, State};
use crate::table::GameTable;
use vellum_card::GrantIx;

/// Gives the spell `spell`, which has just become cast for `costs`, haste and the dies
/// trigger of the blitz it was cast for, if a rule change gave it that blitz. They last after the
/// permanent that gave them has left (see [CR 611.3d]): "If the effect also grants that object an
/// ability that functions only on the battlefield, that ability lasts as long as stated by the effect
/// granting that permission or ability. If no duration is stated, it lasts until the end of the
/// game." So the permanent the spell becomes has them (see [CR 400.7b]): "Effects from static
/// abilities that grant an ability to a permanent spell that functions on the battlefield continue
/// to apply to the permanent that spell becomes". A copy of the spell or of the permanent does not,
/// as they are no copiable values of it (see CR 707.2).
///
/// A face that prints blitz is given them too. Its own abilities ask whether its own blitz was paid
/// for, which it was not (`stack::resolve::cast_for`), so the permanent draws one card (see
/// [CR 702.152b]): "If a permanent has multiple instances of blitz, each one refers only to payments
/// made for that blitz ability as the spell was cast, not to any payments made for other instances of
/// blitz."
///
/// [CR 400.7b]: https://yawgatog.com/resources/magic-rules/#R4007b
/// [CR 611.3d]: https://yawgatog.com/resources/magic-rules/#R6113d
/// [CR 702.152b]: https://yawgatog.com/resources/magic-rules/#R702152b
#[inline]
pub(super) fn keep<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    spell: ObjectRef<L>,
    costs: Castings,
) -> Result<(), Full> {
    if !costs.pays_granted_blitz(t.keyed_grants()) {
        return Ok(());
    }
    attach(s, t, spell)
}

/// Starts the effects of [`keep`] on the spell `spell`.
#[cold]
#[inline(never)]
fn attach<L: Layout>(s: &mut State<L>, t: &GameTable, spell: ObjectRef<L>) -> Result<(), Full> {
    let given = giver::<L>(t).expect("a card of the game gives the blitz that was paid");
    let spell = s.spell(spell).expect("the spell that has just become cast");
    let haste = LayerChange::AddKeywords(Keywords::HASTE);
    s.start_layer_on_spell(given.card, spell, haste, Duration::Indefinite)?;
    let draw = LayerChange::Grant(given.grant, Words::NONE);
    s.start_layer_on_spell(given.card, spell, draw, Duration::Indefinite)
}

/// The dies trigger listed by a face of the game that gives spells blitz. Which of two such cards it
/// is changes nothing, as the ability is the same.
fn giver<L: Layout>(t: &GameTable) -> Option<GrantRef<L>> {
    (0..t.len()).map(L::Card::from_index).find_map(|card| {
        let def = t.def(card);
        def.face_ixs().zip(def.faces).find_map(|(at, face)| {
            let ability = face.grants.iter().position(Ability::is_given_blitz_draw)?;
            let grant = GrantIx::new(u8::try_from(ability).expect("at most 128 grants per card"));
            Some(GrantRef::on_face(t, card, at, grant))
        })
    })
}
