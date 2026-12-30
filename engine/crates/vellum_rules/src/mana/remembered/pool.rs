//! Adding mana that remembers to a pool, and spending it.
//!
//! Implements: none. The module above declares the rules of restricted mana.

use vellum_card::ManaGain;
use vellum_card::{AlsoPays, Behavior, Effect, Players, Rider};
use vellum_kernel::mana_memory::RememberedMana;
use vellum_kernel::mana_memory::marks::maker;
use vellum_kernel::reference::Permanent;

use super::marked::{marks_of, remember_one};
use super::{Paying, chosen_type, rider};
use crate::card::{ManaColor, Words};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{AS_PRINTED, ObjectRef, State};
use crate::table::GameTable;

/// Adds mana in the amount left after replacements. Each unit has its own entry in the
/// pool and remembers the ability's spending restriction and what it reads from its
/// source (see CR 106.6).
pub(in crate::mana) fn add_amount<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    source: Permanent<L>,
    (ability, words): (&'static vellum_card::Ability, &Words),
    color: ManaColor,
    amount: u64,
) -> Result<(), Full> {
    crate::coverage::hit(ability);
    debug_assert!(
        matches!(
            ability.body(),
            Behavior::Data(
                &Effect::Mana(ManaGain::Choice {
                    player: Players::You,
                    ..
                }) | &Effect::Mana(ManaGain::Product {
                    player: Players::You,
                })
            )
        ),
        "a restricted mana ability only adds mana"
    );
    // Of the permanent it was: the ability's cost may have sacrificed it.
    let marks = marks_of(s, t, source.into());
    let made = made_by(s, t, source.slot(), ability, words)?.expect("a restricted mana ability");
    let mana = RememberedMana {
        color,
        marks,
        maker: if names_a_card(ability) {
            made.maker
        } else {
            made_by_permanent(ability, marks, source.into())
        },
        ..made
    };
    let player = s.controller(source.slot());
    add_units(s, sink, source.into(), player, mana, amount)?;
    crate::continuous::layers::refresh(s, t, sink)
}

/// What each unit of mana that `ability` of the permanent in `slot` makes remembers, whatever
/// its color: `None` for an ability whose mana is not restricted. `words` are the text changes that
/// the ability reads through, taken before its cost moves the permanent.
pub(in crate::mana) fn made_by<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &vellum_card::Ability,
    words: &Words,
) -> Result<Option<RememberedMana<L>>, Full> {
    let Some(restriction) = ability.spend() else {
        return Ok(None);
    };
    let source = s.object_ref(slot);
    let marks = marks_of(s, t, source);
    Ok(Some(RememberedMana {
        color: ManaColor::Colorless,
        restriction: t.restriction_id(restriction).expect("numbered"),
        chosen_type: chosen_type(s, slot),
        marks,
        source: s.definition(slot).record(t).0,
        maker: if names_a_card(ability) {
            s.last_exiled(slot)
        } else {
            made_by_permanent(ability, marks, source)
        },
        words: kept_words(s, words)?,
    }))
}

/// Whether the mana of `ability` pays for one card alone, which it remembers in place of the permanent
/// that made it ([`AlsoPays::LastExiledWithThis`]).
fn names_a_card(ability: &vellum_card::Ability) -> bool {
    (ability.spend()).is_some_and(|restriction| restriction.also == AlsoPays::LastExiledWithThis)
}

/// What each unit of mana remembers that a player other than its controller makes with `ability` of
/// the land in `slot`: [`made_by`], with the mana spent only on casting spells besides (see CR
/// 106.6).
#[cold]
pub(in crate::mana) fn made_for_spells<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &vellum_card::Ability,
    words: &Words,
) -> Result<RememberedMana<L>, Full> {
    let marks = marks_of(s, t, s.object_ref(slot));
    Ok(RememberedMana {
        color: ManaColor::Colorless,
        restriction: t.spells_only(ability.spend()),
        chosen_type: chosen_type(s, slot),
        marks,
        source: s.definition(slot).record(t).0,
        maker: made_by_permanent(ability, marks, s.object_ref(slot)),
        words: kept_words(s, words)?,
    })
}

/// The permanent that the mana `ability` of `source` makes remembers: one that asks about its mana
/// ([`maker`]), or one that a spell the mana pays for may be linked to
/// ([`Rider::OfferExileOnResolution`]).
fn made_by_permanent<L: Layout>(
    ability: &vellum_card::Ability,
    marks: u8,
    source: ObjectRef<L>,
) -> Option<ObjectRef<L>> {
    let links = matches!(
        ability.spend().and_then(|restriction| restriction.rider),
        Some(Rider::OfferExileOnResolution { .. })
    );
    maker(marks, source).or(links.then_some(source))
}

/// The index by which mana names `words`, those its source has as it makes the mana
/// ([`State::mana_words`]). Nothing is kept of words that are as printed.
#[inline]
pub(in crate::mana) fn kept_words<L: Layout>(s: &mut State<L>, words: &Words) -> Result<u8, Full> {
    if words.is_none() {
        return Ok(AS_PRINTED);
    }
    s.capture_ability_words(*words)
}

/// Adds `amount` units of `mana` to `player`'s pool, each an entry of its own.
pub(in crate::mana) fn add_units<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    source: ObjectRef<L>,
    player: Seat,
    mana: RememberedMana<L>,
    amount: u64,
) -> Result<(), Full> {
    let source = Some(source);
    for _ in 0..amount {
        let added = s.add_remembered_mana(player, source, mana)?;
        sink.note_from(source, added);
    }
    Ok(())
}

/// Spends the mana that remembers at `index` in `player`'s pool on what `paying` is for. Its
/// rider, if it has one, does what it says to the spell ([`rider::ride`]) or to the activated ability
/// ([`rider::ride_activation`]).
pub(in crate::mana) fn spend<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    index: usize,
    paying: Paying<L>,
) -> Result<ManaColor, Full> {
    let mana = s.spend_remembered_mana(player, index);
    debug_assert!(
        paying.accepts_held(s, t, &mana),
        "mana spent on what its restriction refuses"
    );
    let restriction = t.restriction(mana.restriction);
    match (restriction.rider, paying.object) {
        (Some(rider), Some(spell)) => {
            rider::ride(s, t, player, &mana, spell, restriction, rider)?;
        }
        (Some(Rider::CopyPaidAction { ability }), None) if paying.activates => {
            rider::ride_activation(s, t, player, &mana, restriction, ability)?;
        }
        _ => {}
    }
    remember_one(s, t, player, &paying, &mana)?;
    Ok(mana.color)
}
