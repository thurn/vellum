//! The triggered abilities that effects gave cards in exile
//! ([`vellum_card::KeywordEffect::GainInExile`]) and that static abilities give spells on the stack
//! ([`vellum_card::Modification::GrantToCards`] and [`vellum_card::Governed::GrantCastAbility`]),
//! which no face of the card lists.
//!
//! Implements: none. Finds listeners for the matching that the parent module declares.

use vellum_card::{Ability, Castings, Governed};

use super::other_zones::{Visit, visit_given_to_spell};
use crate::bitboard::Bitboard;
use crate::card::FaceAbility;
use crate::continuous::rule_change::{self, Spelled};
use crate::continuous::spell_cost::{cast_from_its_zone, is_the_first};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::state::{
    AbilityController, AbilityRef, ObjectRef, RuleKind, State, TriggeredAbility, Zone,
};
use crate::table::{Capability, GameTable};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::elsewhere::spell_kind;
use vellum_kernel::listener::exiled_kind;
use vellum_kernel::memos::ObjectMarks;

/// The cards in exile that an effect gave an ability, and the spells that a permanent gives one. A
/// game with neither asks two capabilities and one rule-change set.
#[inline]
pub(super) fn holders<L: Layout>(s: &State<L>, t: &GameTable) -> Bitboard<L::Slot> {
    let mut given_among = Bitboard::EMPTY;
    if t.can(Capability::GivesExiledTriggers) {
        given_among |= s.in_zone(Zone::Exile);
    }
    if t.can(Capability::GivesItsSpellTriggers) {
        given_among |= s.in_zone(Zone::Stack);
    }
    let mut found = if given_among.is_empty() {
        Bitboard::EMPTY
    } else {
        s.cards_given_abilities(t, given_among)
    };
    if !t.rules_of(RuleKind::GrantCastAbility).is_empty() {
        found |= s.in_zone(Zone::Stack);
    }
    found
}

/// Visits the abilities that effects gave the card in `slot`, if it is in exile or a spell, that
/// listen to events of kind `k`, in the order the card gained them. A spell has what the permanents
/// on the battlefield give it as it becomes cast (see [CR 601.2i]): "Any abilities that trigger when
/// a spell is cast or put onto the stack trigger at this time." The triggered ability then waits
/// apart from the permanent that gave it. Each is the card's, as one it prints
/// would be, and each instance triggers (see [CR 113.2c]): "If an object has multiple instances of
/// the same ability, each instance functions independently."
///
/// [CR 113.2c]: https://yawgatog.com/resources/magic-rules/#R1132c
/// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the cast spell's face and the granting permanent's printed grant"
)]
pub(super) fn visit<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    k: EventKind,
    slot: L::Slot,
    controller: AbilityController<L>,
    visit: Visit<'_, L>,
) -> Result<(), Full> {
    let listens_there = match s.object(slot).zone() {
        Zone::Exile => exiled_kind,
        Zone::Stack => spell_kind,
        Zone::Library
        | Zone::Hand
        | Zone::Battlefield
        | Zone::Graveyard
        | Zone::Command
        | Zone::Nowhere
        | Zone::Merged
        | Zone::Outside
        | Zone::Ante => return Ok(()),
    };
    let source = Some(s.object_ref(slot));
    for i in 0u8.. {
        let Some(grant) = s.card_grant(t, slot, i) else {
            break;
        };
        let ability = grant.ability(t);
        let Some(trigger) = ability
            .trigger()
            .filter(|_| listens_there(ability) == Some(k))
        else {
            continue;
        };
        let (face, index) = grant.printed(t);
        let of = AbilityRef {
            source,
            card: grant.card,
            face,
            ability: TriggeredAbility::of(FaceAbility::Grant(index)),
            controller,
        };
        visit(s, trigger, of, None)?;
    }
    if s.object(slot).zone() == Zone::Stack
        && k == EventKind::Cast
        && !t.rules_of(RuleKind::GrantCastAbility).is_empty()
    {
        // A spell also has the cast-time triggered abilities that permanents on the battlefield
        // grant it as it becomes cast (see [CR 601.2i]): "Any abilities that trigger when a spell
        // is cast or put onto the stack trigger at this time." Each granting permanent contributes
        // its own instance (see [CR 113.2c]): "If an object has multiple instances of the same
        // ability, each instance functions independently."
        //
        // [CR 113.2c]: https://yawgatog.com/resources/magic-rules/#R1132c
        // [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
        let player = s.controller(slot);
        let (spell_card, spell_face) = s.definition(slot).record(t);
        let face = t.def(spell_card).face(spell_face);
        let spelled = Spelled::of(s, t, player, slot, face, Castings::NONE);
        // A filter by mana value counts the X announced for the spell (see CR 202.3e).
        let x = (s.spell(s.object_ref(slot)))
            .and_then(|spell| s.spell_entry(spell))
            .map_or(0, |entry| entry.x.to_u64());
        let found: Vec<_> = rule_change::makers(s, t, RuleKind::GrantCastAbility)
            .filter_map(|(maker, id, you)| {
                let rule = t.rule(id);
                let (Governed::GrantCastAbility { spells, grant }
                | Governed::GrantFirstCastAbility { spells, grant }) = rule.what
                else {
                    return None;
                };
                if !crate::filter::is_for(&rule.players, player, you)
                    || !rule_change::accepts_through(
                        spells,
                        face,
                        spelled.as_ref(),
                        x,
                        &s.words_of(maker),
                    )
                    || !cast_from_its_zone(s, t, player, slot, spells)
                    || !is_the_first(s, t, id, player, true)
                {
                    return None;
                }
                // The rule may be that of a card under a merged permanent, whose face has the grant.
                let (card, granter_face) = std::iter::once(s.definition(maker).record(t))
                    .chain(s.merged_faces_now(t, maker))
                    .find(|&(card, face)| {
                        (t.def(card).face(face).abilities.iter())
                            .filter_map(Ability::rule)
                            .any(|made| std::ptr::eq(made, rule))
                    })?;
                Some((card, granter_face, grant))
            })
            .collect();
        for (card, granter_face, grant) in found {
            let Some(trigger) = t.def(card).face(granter_face).grants[grant.index()].trigger()
            else {
                continue;
            };
            let of = AbilityRef {
                source,
                card,
                face: granter_face,
                ability: TriggeredAbility::of(FaceAbility::Grant(grant)),
                controller,
            };
            visit(s, trigger, of, None)?;
        }
    }
    Ok(())
}

/// Records on `spell`, as it becomes cast, that a permanent or one of its own static abilities
/// gives it cascade, so that "a spell with cascade" ([`vellum_card::Filter::HasCascade`]) finds it
/// (see [CR 702.85a]: "Cascade is a triggered ability that functions only while the spell with
/// cascade is on the stack."). It is read before the cast is matched, since the listener that asks
/// may be matched before the granted cascade is visited.
///
/// [CR 702.85a]: https://yawgatog.com/resources/magic-rules/#R70285a
#[inline]
pub(crate) fn note_cascade<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    spell: ObjectRef<L>,
) -> Result<(), Full> {
    if t.can(Capability::GivesItsSpellTriggers)
        || !t.rules_of(RuleKind::GrantCastAbility).is_empty()
    {
        note_given(s, t, spell.slot)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn note_given<L: Layout>(s: &mut State<L>, t: &GameTable, slot: L::Slot) -> Result<(), Full> {
    let Some(player) = s.controller_or_owner(slot) else {
        return Ok(());
    };
    let mut cascades = false;
    let mut look = |_: &mut State<L>, _: &_, of, _| {
        cascades |= super::ability(t, &of).is_cascade();
        Ok(())
    };
    if t.can(Capability::GivesItsSpellTriggers) {
        visit_given_to_spell(s, t, EventKind::Cast, slot, player.into(), &mut look)?;
    }
    visit(s, t, EventKind::Cast, slot, player.into(), &mut look)?;
    if cascades {
        s.mark(slot, ObjectMarks::SPELL_CASCADE)?;
    }
    Ok(())
}
