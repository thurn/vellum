//! The first step of casting a spell: the card moves to the stack, and what lets it be cast is noted
//! on the spell (CR 601.2a).
//!
//! Implements: none. The parent module declares the rules of the steps.

use vellum_card::Castings;
use vellum_kernel::reference::Spell;

use super::super::any_mana::Spends;
use super::super::exiled;
use super::super::graveyard;
use super::super::parts;
use super::super::start::{self, Offered};
use super::super::targets::random;
use super::{advance, announcing, begin_announcing, hit_graveyard_cast_coverage, top};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::FaceIx;
use crate::continuous::rule_change;
use crate::decision::Opt;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::keywords::flashback;
use crate::layout::Layout;
use crate::replacement::event::{self, Reason, Sink};
use crate::state::{
    CastKind, CastStep, Casting, Pending, Permitted, SpellCast, StackEntry, StackItem, State, Zone,
};
use crate::table::{Capability, GameTable};

/// Hides which card the face-down spell in `slot`, just cast from `from`, is from every player
/// but its caster and those who knew the card there, `knew` (see
/// [CR 708.5](https://yawgatog.com/resources/magic-rules/#R7085)): "You can't look at
/// face-down cards in any other zone or face-down spells or permanents controlled by
/// another player." Out of line: only a face-down cast comes here.
#[cold]
#[inline(never)]
fn hide_face_down<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    from: Zone,
    knew: PlayerSet,
) {
    if from == Zone::Hand {
        s.hide_choice_from_hand(slot);
        s.look(sink, player, Bitboard::single(slot));
    } else {
        for opponent in s
            .players()
            .filter(|p| p != player && !knew.contains(p))
            .in_seat_order()
        {
            s.forget(opponent, slot);
        }
    }
}

/// Keeps the state as it is before `player`, who has priority, casts the spell `option` is, where
/// that cast may be undone.
#[inline]
fn keep_before<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    option: Opt<L>,
) -> Result<(), Full> {
    if let Opt::Cast { slot, how } = option {
        super::super::assist::keep_before(s, t, player, slot, how.face())?;
    }
    random::keep_before(s, t, option)
}

/// Notes for the abilities about cards played from exile that `player` casts the card in `slot`, which
/// is still where it is cast from: under what a resolving effect offers, or under the `permission`
/// of an effect. A cast for an added cost (`beside`) is under a permanent's own permission instead.
#[inline]
fn note_playing<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (player, slot): (Seat, L::Slot),
    resolving: Option<&Offered<L>>,
    permission: Option<Permitted<L>>,
    beside: bool,
) -> Result<(), Full> {
    crate::stack::trigger::played_exiled_with(s, t, player, slot)?;
    crate::stack::trigger::played_under(s, t, slot, |_| {
        let permission = permission.filter(|_| !beside);
        (resolving.map(|offered| offered.source)).or(permission.map(|p| p.source))
    });
    Ok(())
}

/// Returns `(escaped, pays_flashback, own_cost, given_flashback)` for a card being cast from
/// `from` with `costs`.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn graveyard_costs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    (from, face, costs): (Zone, FaceIx, Castings),
) -> (bool, bool, bool, bool) {
    let given_flashback =
        t.can(Capability::GivesFlashbackForMana) && costs.pays_granted_flashback(t.keyed_grants());
    if from != Zone::Graveyard || costs.is_empty() {
        return (false, false, false, given_flashback);
    }
    let cast_face = s.copiable(slot).turned(t, face).face(t);
    (
        costs.pays_escape(cast_face, t.keyed_grants()),
        costs.pays_printed_flashback(cast_face) || given_flashback,
        costs.paid(cast_face, t.keyed_grants()).any(|option| {
            option.from_graveyard()
                || super::super::legal::uses_self_cast_permission(cast_face, option.option_kind())
        }) || graveyard::keyed::pays(s, t, player, slot, cast_face, costs),
        given_flashback,
    )
}

/// Whether an effect gave the card in `slot` flashback in its graveyard while it is being cast
/// another way (not for flashback), so mana restricted to spells with flashback can still pay for
/// it once it moves to the stack without starting flashback's exile replacement.
fn had_granted_flashback<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    from: Zone,
    slot: L::Slot,
    pays_flashback: bool,
    permission: Option<Permitted<L>>,
) -> bool {
    from == Zone::Graveyard
        && t.can(Capability::RemembersMana)
        && !pays_flashback
        && !permission.is_some_and(|p| p.terms.is_flashback())
        && flashback::granted_to(s, t, slot)
}

/// Starts on `spell` the flashback replacement, graveyard-cast replacement, or granted-flashback
/// memo it needs once on the stack.
fn note_graveyard_cast<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    spell: Spell<L>,
    face: FaceIx,
    costs: Castings,
    (pays_flashback, own_cost, had_flashback): (bool, bool, bool),
) -> Result<(), Full> {
    if had_flashback {
        s.remember(spell.slot(), crate::state::Memo::HadFlashback)?;
    }
    if pays_flashback {
        flashback::begin_paid(s, spell, top(s).card())
    } else if own_cost {
        super::super::stack::begin_graveyard_cast(s, t, spell, top(s).card(), face, costs)
    } else {
        Ok(())
    }
}

/// Begins casting a spell: moves it to the stack and starts the machine.
///
/// [CR 601.2a](https://yawgatog.com/resources/magic-rules/#R6012a): "To propose the casting of
/// a spell, a player first moves that card ... from where it is to the stack. It becomes the
/// topmost object on the stack. ... and that player becomes its controller."
///
/// See [CR 712.8b](https://yawgatog.com/resources/magic-rules/#R7128b): "A player casting a modal
/// double-faced card ... chooses which face they are casting before putting it onto the
/// stack." See [CR 716.3b]: "While on the stack as an Adventure, the spell has only its
/// alternative characteristics."
///
/// `under` is the permission its caster chose to cast it from a graveyard or a library under, if asked
/// ([`graveyard::ask_which`]).
///
/// [CR 716.3b]: https://yawgatog.com/resources/magic-rules/#R7163b
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(crate) fn begin_cast<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    option: Opt<L>,
    resolving: Option<&Offered<L>>,
    under: Option<graveyard::Under<L>>,
) -> Result<(), Full> {
    let Opt::Cast { slot, how } = option else {
        unreachable!("a cast option");
    };
    let (face, costs) = how.parts();
    let from = s.object(slot).zone();
    if resolving.is_none() {
        keep_before(s, t, player, option)?;
    }
    let (escaped, pays_flashback, own_cost, given_flashback) =
        graveyard_costs(s, t, player, slot, (from, face, costs));
    // An immediate cast uses the resolving effect's permission (see CR 608.2g).
    // A cast with escape, flashback, retrace or disturb is its own way to cast the card from
    // a graveyard (see CR 702.81a, see CR 118.9a), so a flashback permission the card also has does
    // nothing to it.
    let permission = if resolving.is_none() && !own_cost {
        // One that asks for life allows only that cast, so any other is by another permission.
        start::permission(s, t, player, slot, face)
            .filter(|p| !p.terms.is_for_life() || costs.is_free())
            .map(|p| {
                if costs.is_free() && t.can(Capability::AlternativeCostRule) {
                    super::super::legal::free::permission_of_free_cast(s, t, player, slot, face, p)
                } else {
                    p
                }
            })
    } else {
        None
    };
    let had_flashback = had_granted_flashback(s, t, from, slot, pays_flashback, permission);
    // Read payment rules from a permanent that exiled this card while it is still in exile; a
    // standing rule change on such spells applies under any permission.
    let beside = from == Zone::Exile && costs.added_way().is_some();
    let standing = resolving.is_none() && permission.is_none() && !beside;
    let spends = Spends::beginning(s, t, player, slot, face, standing);
    let counters = standing
        .then(|| exiled::counters_of_cast(s, t, player, slot, face, costs))
        .flatten();
    let less = exiled::less_of_cast(s, t, player, slot, standing);
    // The rule change that lets a player cast the top card of their library for life is about
    // the card there, so what it asks is noted before the card moves (see CR 601.2a).
    let for_life = resolving.map_or_else(
        || super::super::life_for_mana::chosen(s, t, player, slot, face, costs),
        |offered| offered.terms.pay_life_mana_value,
    );
    let from_top = from == Zone::Library
        && resolving.is_none()
        && super::super::legal::relies_on_library_top(s, t, player, (slot, face), costs);
    let chose = under.and_then(graveyard::Under::permanent);
    let mut relied = from_top
        .then(|| super::super::legal::use_library_permission(s, t, player, (slot, face), chose))
        .transpose()?
        .unwrap_or_default();
    let free_from = (from, costs.is_free(), resolving.is_none(), standing);
    let card = (player, slot, face);
    let exiled_type = exiled::begin_from_exile(s, t, card, free_from, &mut relied.maker)?;
    // A card in exile that holds an effect "until this card is cast from exile" holds it as a spell.
    let held = if from == Zone::Exile && t.can(Capability::UntilCastFromExile) {
        s.held_until_cast(slot)
    } else {
        Vec::new()
    };
    // So is what the resolving effect's offer has its caster pay in counters.
    let for_counters = super::super::counters_for_mana::chosen(
        s,
        t,
        player,
        slot,
        face,
        resolving.map(|offered| offered.terms),
    );
    let from_graveyard_permission = from == Zone::Graveyard
        && resolving.is_none()
        && permission.is_none()
        && !own_cost
        && !(rule_change::plays_as_held(s, t, player, slot)
            && super::super::legal::use_self_graveyard_permission(s, t, player, slot, face))
        && t.can(Capability::CastsFromGraveyard);
    // The rule change that lets the player cast it from there, if one does, says what more it
    // costs and how its permanent enters, so it is noted on the spell.
    let under = graveyard::to_cast_under(s, t, player, option, from_graveyard_permission, under);
    if cfg!(debug_assertions) {
        hit_graveyard_cast_coverage(s, t, slot, face, costs, from, escaped);
        flashback::hit_granted(s, t, slot, permission, given_flashback);
    }
    // CR 702.37c: "Put it onto the stack (as a face-down spell with the same characteristics)".
    // CR 708.4: "Objects that are cast face down are turned face down before they are put
    // onto the stack". The stack record carries only the public characteristics.
    // The players know which cards may be played from outside the game, but not which of them this is.
    let down = face.is_face_down().then(|| {
        if from == Zone::Outside {
            PlayerSet::default()
        } else {
            s.who_knows(slot)
        }
    });
    if from == Zone::Outside {
        if standing {
            graveyard::outside::use_permission(s, t, player, slot, face)?;
        }
        s.admit_offered(t, slot);
    }
    let undone = super::super::assist::undone_before(s, t, slot);
    // The player who casts a card from a shared library or graveyard takes it.
    note_playing(s, t, (player, slot), resolving, permission, beside)?;
    event::move_one_by(s, t, sink, player, slot, Zone::Stack, Reason::Cast)?;
    let card = if let Some(knew) = down {
        hide_face_down(s, sink, player, slot, from, knew);
        t.face_down_copy::<L>()
    } else {
        s.definition(slot).record(t).0
    };
    let spell = s
        .spell(s.object_ref(slot))
        .expect("a card just put on the stack");
    s.become_spell(spell, face, player);
    if face == FaceIx::BACK && s.object(slot).is_token() {
        s.set_prepare_spell_owner(spell, player);
    }
    s.put_on_stack(
        sink,
        StackEntry::new(StackItem::Spell {
            object: spell.into(),
            controller: player,
            card,
            face,
            costs,
            paid: None,
        }),
    )?;
    if let Some(mana) = undone {
        s.note_undone_assist(spell.slot(), mana)?;
    }
    parts::kept::set_apart_for_top(s, t, sink)?;
    super::super::stack::remember_cast_from(s, t, spell, face, card, from)?;
    if let Some(permission) = permission {
        start::begin_on_spell(s, spell, permission)?;
    }
    // An effect that offers several casts as it resolves withdraws the rest once they are over.
    if from == Zone::Outside && resolving.is_none() {
        s.withdraw_offered()?;
    }
    if let Some(offered) = resolving {
        offered.begin_on_spell(s, t, spell, face)?;
    }
    spends.begin_on_spell(s, spell, card)?;
    if !t
        .rules_of(crate::state::RuleKind::SpendAnyTypeForOneSpell)
        .is_empty()
    {
        #[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
        let cast_face = t.def(card).face(face);
        let free = costs.is_free() || resolving.is_some_and(|offered| offered.terms.free);
        super::super::one_spell::note(s, t, player, (spell, card), (cast_face, costs, free))?;
    }
    exiled::begin_on_spell(s, spell, card, counters, less)?;
    let asks_exiled_type = exiled::once_per_type::begin(s, spell, card, exiled_type)?;
    super::super::legal::begin_under(s, t, player, relied, spell)?;
    let uses_later = graveyard::begin(
        s,
        t,
        player,
        spell,
        card,
        (under, from_graveyard_permission),
    )?;
    if from == Zone::Graveyard
        && let Some(way) = costs.added_way()
    {
        graveyard::begin_added(s, t, player, spell, card, way)?;
    }
    s.hold_again(spell.slot(), &held)?;
    if for_life {
        super::super::life_for_mana::begin(s, spell)?;
    }
    if let Some(counters) = for_counters {
        super::super::counters_for_mana::begin(s, spell, counters)?;
    }
    note_graveyard_cast(
        s,
        t,
        spell,
        face,
        costs,
        (pays_flashback, own_cost, had_flashback),
    )?;
    // A permission's "without paying its mana cost" is an alternative cost (see CR 118.9), and
    // so is the one a rule change gives ([`Castings::FREE`]) and paying counters for the
    // spell's mana value.
    let free = resolving.is_some_and(Offered::waives_mana_cost)
        || permission.is_some_and(|p| p.terms.waives_mana_cost())
        || costs.is_free();
    let kind = CastKind::Spell(SpellCast::new(free, resolving.is_some()));
    // A spell that asks its caster nothing is paid for at once, and nothing would say that it is
    // being cast. The card now on top of the library lends no ability until it is (see CR 401.5).
    // An ability that triggers on a sacrifice made while casting asks the same ([`super::super::in_progress`]).
    if from == Zone::Library && t.can(Capability::LendsLibraryTop)
        || t.can(Capability::WatchesCastSacrifices)
    {
        let begun = Casting::new(player, kind, CastStep::TargetCount);
        s.ask(Pending::Casting(Casting { from, ..begun }));
    }
    let mut c = Casting {
        from,
        ..Casting::new(player, kind, announcing(s, t, free))
    }
    .with_graveyard_permission(uses_later)
    .with_phyrexian_life(u8::from(for_life));
    if (uses_later && graveyard::asks(s, t, player, under)?) || asks_exiled_type {
        c.step = CastStep::GraveyardType;
    } else {
        begin_announcing(s, t, sink, &mut c)?;
    }
    advance(s, t, sink, c)
}
