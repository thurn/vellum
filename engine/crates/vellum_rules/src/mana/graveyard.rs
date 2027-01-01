//! Mana abilities of cards in a graveyard, as "{1}, Exile this card from your graveyard: Add one
//! mana of any color." says ([`is_graveyard_mana`]). Such a card in the payer's graveyard is a
//! priced source that a payment uses up (`mana::rich`'s `graveyard`), and an option at priority
//! for a player who taps ahead. Nothing here is read in a game whose cards have no such ability
//! ([`Capability::GraveyardMana`]).
//!
//! The player whose graveyard holds the card may activate the ability whenever they could
//! activate any other mana ability. In the shared-deck format that is either player: they share
//! one graveyard, and nobody owns its cards (see [CR 605.3a]): "A player may activate an activated mana ability whenever they have
//! priority, whenever they are casting a spell or activating an ability that requires a mana
//! payment, or whenever a rule or effect asks for a mana payment". A card being cast from a
//! graveyard is never its own source: it is on the stack before its cost is paid (see
//! [CR 601.2a]).
//!
//! Implements: none. Finds and activates the sources `mana::pay` pays with.
//!
//! [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
//! [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a

use vellum_kernel::UnsignedNumber as _;

use crate::bitboard::Bitboard;
use crate::card::{Ability, ManaColor, ObjectAbility};
use crate::continuous::ability_cost::{Begins, reduced_mana_at};
use crate::continuous::rule_change::{self, card_mana_locked};
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Reason, Sink};
use crate::state::{ObjectRef, State, Zone, ZoneKey};
use crate::table::{Capability, GameTable, is_graveyard_mana};

use super::pool::Funds;
use super::{KINDS, production, resolved};

/// The mana ability of the card in `slot` that works in a graveyard, if it is in one and has one
/// `player` may activate: none of a card with a name whose abilities are prohibited
/// ([`card_mana_locked`]). The caller passes the player whose graveyard it is: in the shared-deck
/// format both players share one graveyard and nobody owns its cards.
pub(super) fn ability_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<(ObjectAbility, &'static Ability)> {
    if s.object(slot).zone() != Zone::Graveyard {
        return None;
    }
    s.abilities(t, slot)
        .find(|&(_, a)| is_graveyard_mana(a) && !card_mana_locked(s, t, player, slot))
}

/// Whether the card in `slot` of `player`'s graveyard has a mana ability that exiles it from there
/// and that `player` may activate.
pub(crate) fn makes_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    t.can(Capability::GraveyardMana) && ability_of(s, t, player, slot).is_some()
}

/// Whether `ability` of the object in `slot` is a mana ability of a card in a graveyard, which
/// [`begin`] activates at priority rather than the casting steps.
#[inline]
pub(super) fn is_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    t.can(Capability::GraveyardMana)
        && ability_of(s, t, super::price::payer(s, t, slot), slot)
            .is_some_and(|(id, _)| id == ability)
}

/// The cards in `player`'s graveyard that make mana there whose price they can pay now.
fn payable<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    let cards = s
        .zone(ZoneKey::Of(player, Zone::Graveyard))
        .filter(|slot| ability_of(s, t, player, slot).is_some());
    if cards.is_empty() {
        return cards;
    }
    // More sources than the layout holds: tapping ahead is never needed.
    let Ok(funds) = Funds::of(s, t, player) else {
        return Bitboard::EMPTY;
    };
    cards.filter(|slot| {
        ability_of(s, t, player, slot).is_some_and(|(ability, a)| {
            let price = reduced_mana_at(s, t, player, slot, a, 0, Begins::Later);
            super::price::pays(
                s,
                t,
                &funds,
                player,
                price,
                Bitboard::single(slot),
                (slot, ability, a),
            )
        })
    })
}

/// Adds to `out` an option to activate the mana ability of each card in `player`'s graveyard that
/// makes mana there and whose price they can pay, one of each set of interchangeable cards (§7.2):
/// what priority offers beside the permanents' mana abilities (`mana::standalone_options`). A list
/// these would fill takes as many as fit, as tapping ahead is never needed.
#[cold]
#[inline(never)]
pub(super) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) {
    let cards = crate::engine::collapse(s, payable(s, t, player));
    let _full = Candidates::<L>::extend_options(out, cards, |out, slot| {
        if let Some((ability, _)) = ability_of(s, t, player, slot) {
            out.push(Opt::Activate { slot, ability })?;
        }
        Ok(())
    });
}

/// Whether priority offers `player` the mana ability of the card in `slot` from their graveyard
/// ([`options`]): a card the client may not refuse on a click, as a click activates it. Only a
/// player who floats mana is offered it (`mana::standalone_options`).
pub(crate) fn offered<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, slot: L::Slot) -> bool {
    t.can(Capability::GraveyardMana)
        && s.profile().floats_for(player)
        && payable(s, t, player).contains(slot)
}

/// Begins to activate at priority `ability`, a mana ability of the card in `slot` of a graveyard:
/// pays its price, and then [`finish`]es it.
#[cold]
#[inline(never)]
pub(crate) fn begin<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    ability: ObjectAbility,
) -> Result<(), Full> {
    let player = super::price::payer(s, t, slot);
    let Some((_, printed)) = ability_of(s, t, player, slot).filter(|&(id, _)| id == ability) else {
        return Ok(());
    };
    // See CR 117.3c: "If a player has priority when they ... activate an ability ..., that player
    // receives priority afterward."
    s.reset_passes();
    super::price::begin_price(s, t, sink, slot, ability, printed)
}

/// Pays the rest of the cost of `printed`, the mana ability `ability` of the card in `slot` of
/// `player`'s graveyard, once its price is paid: exiles the card. Then adds its mana, asking
/// `player` for the color where the ability lets them choose (see [CR 605.3b]): "Rather, it
/// resolves immediately after it is activated."
///
/// [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b
#[cold]
#[inline(never)]
pub(super) fn finish<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    printed: &'static Ability,
) -> Result<(), Full> {
    rule_change::graveyard_ability_begun(s, t, slot, player)?;
    let watched = resolved::begin(s, t, player, slot, false)?;
    let words = s.ability_words(t, slot, ability);
    let source = s.object_ref(slot);
    event::move_one_by(s, t, sink, player, slot, Zone::Exile, Reason::Exile)?;
    crate::coverage::hit(printed);
    if let Some(watched) = watched {
        let made = printed.produces();
        let kinds = super::changes::recolored_kinds(s, t, player, made.colors);
        watched.begin_product(s, t, sink, source, made.amount.into(), kinds)?;
    }
    production::add_untapped(s, t, sink, source, player, printed, words)
}

/// Activates in a payment the mana ability `ability` of the card in `slot` of `player`'s
/// graveyard, whose price is paid: exiles the card and adds `made`, the mana the plan chose.
#[cold]
#[inline(never)]
pub(super) fn activate_planned<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    made: [L::Mana; KINDS],
) -> Result<(), Full> {
    let (_, printed) =
        ability_of(s, t, player, slot).expect("a card that makes mana in a graveyard");
    rule_change::graveyard_ability_begun(s, t, slot, player)?;
    let watched = resolved::begin(s, t, player, slot, false)?;
    let source: ObjectRef<L> = s.object_ref(slot);
    event::move_one_by(s, t, sink, player, slot, Zone::Exile, Reason::Exile)?;
    crate::coverage::hit(printed);
    let (mut total, mut kinds) = (0u64, 0u8);
    for (k, &n) in made.iter().enumerate() {
        if n.to_u64() == 0 {
            continue;
        }
        let added = s.add_mana(player, Some(source), ManaColor::ALL[k], n)?;
        sink.note_from(Some(source), added);
        total = total.saturating_add(n.to_u64());
        kinds |= 1 << k;
    }
    if let Some(watched) = watched {
        watched.finish_with_total(s, t, sink, source, total, kinds)?;
    }
    crate::continuous::layers::refresh(s, t, sink)
}
