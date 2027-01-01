//! Effects from the state's stores that apply independently of a static ability.
//!
//! Implements: none. Lists resolved continuous effects and keyword counter grants for CR 613.

use vellum_card::{GrantIx, Keywords, Words};
use vellum_kernel::derive::Rederive;

use super::{Apply, Applying, Target};
use crate::fixed::Full;
use crate::ids::CardId;
use crate::layout::{Layout, index};
use crate::state::{GrantSource, LayerChange, Permanents, Zone};
use crate::table::{Capability, GameTable};

/// Lists all changes from the state stores alongside static abilities in the same queue.
/// Use each change's layer and the timestamp of the effect or counter that supplied it
/// (see CR 613.7).
#[inline]
pub(super) fn list<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    list: &mut Option<Applying<L>>,
) -> Result<(), Full> {
    let listed = list_resolved(s, list);
    let listed = if s.has_sheets() {
        listed.and(list_stickers(s, t, list))
    } else {
        listed
    };
    let listed = if t.can(Capability::KeywordCounters) {
        listed.and(list_counters(s, t, list))
    } else {
        listed
    };
    let listed = if t.can(Capability::HasCipher) {
        listed.and(list_encoded(s, t, list))
    } else {
        listed
    };
    if t.can(Capability::ExilesLinkedGrant) {
        listed.and(list_exiled_grants(s, t, list))
    } else {
        listed
    }
}

/// Lists the power and toughness stickers on permanents, each with its own timestamp (see
/// [CR 613.7k](https://yawgatog.com/resources/magic-rules/#R6137k)), which set the values of a
/// creature in layer 7b (see CR 123.8), and each ability of the ability stickers on permanents, which
/// layer 6 gives them (see CR 123.7), so an effect that removes abilities takes away those of the
/// stickers that were there before it.
#[cold]
#[inline(never)]
fn list_stickers<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    list: &mut Option<Applying<L>>,
) -> Result<(), Full> {
    for sticker in s.permanents_stickered_sizes() {
        let Some(position) = s.battlefield_position(sticker.slot) else {
            continue;
        };
        let target = Target::Position(index::<L>(position));
        let change = LayerChange::SetStickerPt(sticker.power, sticker.toughness);
        push(
            list,
            sticker.timestamp,
            target,
            sticker.source,
            change,
            None,
        )?;
    }
    for given in s.permanents_sticker_grants(t) {
        let Some(position) = s.battlefield_position(given.slot) else {
            continue;
        };
        let on = Target::Position(index::<L>(position));
        let change = LayerChange::Grant(given.grant.grant, Words::NONE);
        let from = Some(given.source);
        push::<L>(list, given.timestamp, on, given.grant.card, change, from)?;
    }
    Ok(())
}

/// Lists the continuous effects of resolved spells and abilities that change a permanent
/// on the battlefield now, for [`super::recompute`] to apply with the static abilities' in layer
/// and timestamp order. The kernel has ended those on objects that left their zone.
///
/// An effect is one entry, whether it changes one permanent or a set of them: the list is
/// as long as the effects are many, whatever the size of a set. [`Full`] if one had no
/// place.
#[inline]
fn list_resolved<L: Layout>(
    s: &Rederive<'_, L>,
    list: &mut Option<Applying<L>>,
) -> Result<(), Full> {
    let mut listed = Ok(());
    for (effect, (e, on, change)) in s.layer_effects().enumerate() {
        let target = match on {
            Permanents::One(object) => {
                let slot = object.slot;
                if s.object(slot).zone() != Zone::Battlefield {
                    continue;
                }
                let Some(position) = s.battlefield_position(slot) else {
                    continue;
                };
                Target::Position(index::<L>(position))
            }
            // One effect on the permanents it locked in, with its one timestamp
            // (see [CR 613.7](https://yawgatog.com/resources/magic-rules/#R6137)); the members
            // are read as it applies.
            Permanents::Set(set) => Target::Set(set),
        };
        let grant_source = matches!(
            change,
            LayerChange::Grant(..)
                | LayerChange::GrantAbout { .. }
                | LayerChange::ProtectChosen { .. }
                | LayerChange::Protect { .. }
                | LayerChange::LoseProtectionFrom(_)
                | LayerChange::LendCard { .. }
                | LayerChange::LoseThisAbility(_)
        )
        .then(|| GrantSource::Effect(index::<L>(effect)));
        let pushed = push(list, e.timestamp, target, e.source, change, grant_source);
        listed = listed.and(pushed);
    }
    listed
}

/// Lists each keyword counter on a permanent (see [CR 122.1b]): "A keyword counter on a
/// permanent or on a card in a zone other than the battlefield causes that object to gain
/// that keyword." Layer 6 applies the grant at the counter's timestamp (see CR 613.1f,
/// see CR 613.7c), so removing abilities can remove the keyword without removing the counter.
/// A decayed counter also grants the keyword's triggered ability, at the same timestamp, and
/// an exalted counter grants that ability alone ([`GameTable::counter_grant`]).
///
/// [CR 122.1b]: https://yawgatog.com/resources/magic-rules/#R1221b
#[cold]
#[inline(never)]
fn list_counters<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    list: &mut Option<Applying<L>>,
) -> Result<(), Full> {
    for (slot, kind, timestamp) in s.keyword_counters() {
        let Some(position) = s.battlefield_position(slot) else {
            continue;
        };
        let on = Target::Position(index::<L>(position));
        let keywords = kind.keywords();
        if keywords != Keywords::NONE {
            let change = LayerChange::AddKeywords(keywords);
            push::<L>(list, timestamp, on, L::Card::FIRST, change, None)?;
        }
        if kind.grants_ability()
            && let Some(ability) = t.counter_grant::<L>(kind)
        {
            let change = LayerChange::Grant(ability.grant, Words::NONE);
            let from = Some(GrantSource::Counter);
            push::<L>(list, timestamp, on, ability.card, change, from)?;
        }
    }
    Ok(())
}

/// Lists each exiled cipher card encoded on a permanent on the battlefield (see [CR 702.99a]):
/// "For as long as this card is encoded on that creature, that creature has ‘Whenever this creature
/// deals combat damage to a player, you may copy the encoded card and you may cast the copy
/// without paying its mana cost.’" Layer 6 applies the grant at the timestamp when the card was
/// encoded (see CR 613.1f and see CR 613.7a), so an ability-removing effect applied before encoding
/// leaves the cipher trigger intact, while one applied after removes it without unencoding the
/// card.
///
/// [CR 702.99a]: https://yawgatog.com/resources/magic-rules/#R70299a
#[cold]
#[inline(never)]
fn list_encoded<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    list: &mut Option<Applying<L>>,
) -> Result<(), Full> {
    let Some(cipher) = t.cipher_card() else {
        return Ok(());
    };
    for (card, host, timestamp) in s.encoded() {
        let Some(position) = s.battlefield_position(host) else {
            continue;
        };
        let on = Target::Position(index::<L>(position));
        let change = LayerChange::Grant(GrantIx::new(0), Words::NONE);
        let from = Some(GrantSource::Permanent(card));
        push::<L>(list, timestamp, on, cipher, change, from)?;
    }
    Ok(())
}

/// Lists each exiled card linked to a battlefield permanent for a granted combat-damage
/// copy-and-cast trigger ([`vellum_kernel::Memo::ExiledCombatCast`], see CR 607.2a and see
/// CR 613.7a).
#[cold]
#[inline(never)]
fn list_exiled_grants<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    list: &mut Option<Applying<L>>,
) -> Result<(), Full> {
    let Some(granted) = t.exiled_combat_cast_card() else {
        return Ok(());
    };
    for (card, host, timestamp) in s.exiled_combat_casts() {
        let Some(position) = s.battlefield_position(host) else {
            continue;
        };
        let on = Target::Position(index::<L>(position));
        let change = LayerChange::Grant(GrantIx::new(0), Words::NONE);
        let from = Some(GrantSource::Permanent(card));
        push::<L>(list, timestamp, on, granted, change, from)?;
    }
    Ok(())
}

/// A change from a store took effect when it was recorded. It has no static ability whose
/// existence must be checked as its layer applies (see CR 611.2 and CR 613.6).
#[inline]
fn push<L: Layout>(
    list: &mut Option<Applying<L>>,
    timestamp: u16,
    target: Target<L>,
    source: L::Card,
    change: LayerChange<L>,
    grant_source: Option<GrantSource<L>>,
) -> Result<(), Full> {
    list.get_or_insert_with(Default::default).push(Apply {
        layer: change.layer(),
        timestamp,
        order: 0,
        part: 0,
        target,
        source,
        change,
        from: None,
        grant_source,
        parts: 1,
    })
}
