//! How a permanent enters, tapped or with counters: those other permanents' replacement effects add
//! ("Each other non-Human creature you control enters with an additional +1/+1 counter on
//! it"), then the replacement effects of counters being put, which change how many.
//!
//! Implements: none. The parent module owns the replacements of entering (see CR 614.12).

use vellum_card::{Amount, ChosenKind, Node, Objects, PaidAmount, Rider};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::elsewhere::enters_with_counters;
use vellum_kernel::filter::names_as_x;
use vellum_kernel::mana_memory::RestrictionId;
use vellum_kernel::mana_memory::marks::ManaMark;
use vellum_kernel::query::Copiable;

use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityKind, ObjectAbility, Replaced, Replacement, Rewrite};
use crate::continuous::layers;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Number, Queue as _, UnsignedNumber as _};
use crate::replacement::Move;
use crate::replacement::entry_choice::Tribute;
use crate::replacement::event::{Entry, ReplacementKind, Sink};
use crate::replacement::lasting;
use crate::state::{AbilityMask, Continuous, CounterKind, Duration, State, Zone};
use crate::table::GameTable;

/// The controller applies effects that grant creature types first, so the other replacements
/// can count those types. See [CR 616.1f]: "Once the chosen effect has been applied, this
/// process is repeated (taking into account only replacement or prevention effects that would
/// now be applicable) until there are no more left to apply."
///
/// A new type can make an earlier filter match. Each ability of each permanent applies
/// only once (see CR 614.5), even when several give the same type and each gives counters.
///
/// [CR 616.1f]: https://yawgatog.com/resources/magic-rules/#R6161f
#[cold]
#[inline(never)]
pub(super) fn give_types<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: &mut Entry<L>,
    copied: Option<Copiable<L>>,
    controller: Seat,
) -> Result<(), Full> {
    let enters = |_, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces:
                Replaced::Enters {
                    objects,
                    not_cast: false,
                },
            rewrite: Rewrite::EntersWithCountersAs(kind, amount, subtype),
        } if a.kind() == AbilityKind::Replacement && a.zones().contains(Zone::Battlefield) => {
            Some((objects, kind, amount, subtype))
        }
        _ => None,
    };
    let mut applied = <L::Queue<(L::Slot, ObjectAbility), 8>>::default();
    loop {
        let before = entry.gained;
        for (p, ability, a, (objects, kind, amount, subtype)) in
            super::super::replacements(s, t, ReplacementKind::EntersWithType, enters)
        {
            if p == slot || applied.as_slice().contains(&(p, ability)) {
                continue;
            }
            let you = s.controller(p);
            let x = names_as_x(s, t, p, objects);
            let current = Entry {
                controller: Some(controller),
                ..*entry
            };
            if !layers::entered(s, t, slot, current, copied, |copy| {
                objects.matches_x(copy, t, slot, you, &s.words_of(p), x)
            })? {
                continue;
            }
            crate::coverage::hit(a);
            applied.push((p, ability))?;
            entry.gains(subtype)?;
            let n = count::<L>(crate::interpret::amount_for(s, t, p, you, *amount)?)?;
            if !n.is_zero() {
                entry.enters_with(kind, n)?;
            }
        }
        if entry.gained == before {
            return Ok(());
        }
    }
}

/// What a permanent on the battlefield gives another as it enters.
#[derive(Clone, Copy)]
enum Given {
    Counters(CounterKind, &'static Amount),
    /// One of each kind on the permanent with the ability ([`Rewrite::WithEachCounterKindOn`]).
    EachKind,
    Tapped {
        attacking: bool,
    },
    /// Tapped, if a player the filter names played it ([`Replaced::EntersPlayed`]).
    TappedIfPlayed,
}

/// `entry` with the tapped status and counters that permanents on the battlefield give
/// to the object in `slot` as it enters (see [CR 614.12]): "To determine which replacement
/// effects apply and how they apply, check the characteristics of the permanent as it would
/// exist on the battlefield". So a creature an effect would make a Goblin there gets a counter
/// for Goblins. Each filter is read for its permanent's controller, with the value that
/// permanent chose as it entered ([`State::chosen_x`]): Metallic Mimic's "of the chosen type".
/// The permanent entering is not yet on the battlefield, so its own such ability adds nothing
/// ("each other"). Counters of the kind it already enters with are added to those; another
/// kind is [`Entry::additional`]. Also whether one has it enter attacking
/// ([`Rewrite::EntersTappedAndAttacking`]), for [`super::attacking::whom`] to ask what.
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
fn others_entering<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    mut entry: Entry<L>,
    copied: Option<Copiable<L>>,
    controller: Seat,
) -> Result<(Entry<L>, bool), Full> {
    let mut attacks = false;
    // One that says its card is in a graveyard does nothing here (see CR 113.6b).
    let permanent_has =
        |a: &Ability| a.kind() == AbilityKind::Replacement && a.zones().contains(Zone::Battlefield);
    let played_by = entry.played_by;
    let cast_from_hand = t.can(crate::table::Capability::RemembersCastZone)
        && s.object(slot).zone() == Zone::Stack
        && s.cast_from_own(slot) == Some(Zone::Hand);
    let enters = |_, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces:
                Replaced::Enters {
                    objects,
                    not_cast: false,
                },
            rewrite:
                Rewrite::EntersWithCounters(
                    kind,
                    amount @ (Amount::Fixed(_)
                    | Amount::Tally(..)
                    | Amount::Distinct(vellum_card::Quality::CreatureType, _)
                    | Amount::PlayersWithMore(..)
                    | Amount::PlayersWithAtLeastMore(..)
                    | Amount::PlayersWho(..)
                    | Amount::Power(Objects::This)
                    | Amount::Toughness(Objects::This)
                    | Amount::Counters(Objects::This, _)
                    | Amount::Paid(
                        PaidAmount::ManaSpentFrom {
                            objects: Objects::Those,
                            ..
                        }
                        | PaidAmount::ManaSpentFromType {
                            objects: Objects::Those,
                            ..
                        },
                    )
                    | Amount::Count(_)),
                ),
        } if permanent_has(a) => Some((objects, Given::Counters(kind, amount))),
        Replacement {
            replaces: Replaced::EntersNotCastFromHand(objects),
            rewrite:
                Rewrite::EntersWithCounters(
                    kind,
                    amount @ (Amount::Fixed(_)
                    | Amount::Tally(..)
                    | Amount::Distinct(vellum_card::Quality::CreatureType, _)
                    | Amount::PlayersWithMore(..)
                    | Amount::PlayersWithAtLeastMore(..)
                    | Amount::PlayersWho(..)
                    | Amount::Power(Objects::This)
                    | Amount::Toughness(Objects::This)
                    | Amount::Counters(Objects::This, _)
                    | Amount::Paid(
                        PaidAmount::ManaSpentFrom {
                            objects: Objects::Those,
                            ..
                        }
                        | PaidAmount::ManaSpentFromType {
                            objects: Objects::Those,
                            ..
                        },
                    )
                    | Amount::Count(_)),
                ),
        } if permanent_has(a) && !cast_from_hand => Some((objects, Given::Counters(kind, amount))),
        Replacement {
            replaces:
                Replaced::Enters {
                    objects,
                    not_cast: false,
                },
            rewrite: Rewrite::WithEachCounterKindOn(Objects::This),
        } if permanent_has(a) => Some((objects, Given::EachKind)),
        Replacement {
            replaces:
                Replaced::Enters {
                    objects,
                    not_cast: false,
                },
            rewrite: rewrite @ (Rewrite::EntersTapped | Rewrite::EntersTappedAndAttacking),
        } if permanent_has(a) => Some((
            objects,
            Given::Tapped {
                attacking: rewrite == Rewrite::EntersTappedAndAttacking,
            },
        )),
        Replacement {
            replaces: Replaced::EntersPlayed(objects),
            rewrite: Rewrite::EntersTapped,
        } if permanent_has(a) && played_by.is_some() => Some((objects, Given::TappedIfPlayed)),
        _ => None,
    };
    let as_it_enters = Entry {
        controller: Some(controller),
        ..entry
    };
    for (p, _, a, (objects, given)) in
        super::super::replacements(s, t, ReplacementKind::Counters, enters)
    {
        if p == slot {
            continue;
        }
        let (you, words) = (s.controller(p), s.words_of(p));
        let x = names_as_x(s, t, p, objects);
        // "Played by your opponents" reads the player who played it as its controller.
        let read = if let Given::TappedIfPlayed = given {
            Entry {
                controller: played_by,
                ..as_it_enters
            }
        } else {
            as_it_enters
        };
        let passes = layers::entered(s, t, slot, read, copied, |as_it_would_exist| {
            objects.matches_x(as_it_would_exist, t, slot, you, &words, x)
        })?;
        if !passes {
            continue;
        }
        crate::coverage::hit(a);
        if let Given::TappedIfPlayed = given {
            entry.tapped = true;
        } else if let Given::Counters(kind, amount) = given {
            let n = if let Amount::Fixed(n) = *amount {
                L::Count::from(n)
            } else if let Some((_, mark)) = ManaMark::asked(Node::Amount(amount)) {
                // Of the spell that is becoming this permanent: none where it was not cast.
                (t.mana_mark(mark)).map_or(L::Count::ZERO, |mark| {
                    as_it_enters.spent_from[usize::from(mark)]
                })
            } else {
                // Read for the permanent with the ability: "for each land that entered the
                // battlefield under your control this turn", "for each Angel you already
                // control". What is entering is not on the battlefield yet, so it is not counted.
                count::<L>(crate::interpret::amount_for(s, t, p, you, *amount)?)?
            };
            if !n.is_zero() {
                entry.enters_with(kind, n)?;
            }
        } else if let Given::EachKind = given {
            super::copied_counters::give_one_of_each(s, sink, slot, &mut entry, p)?;
        } else if let Given::Tapped { attacking } = given {
            attacks |= attacking;
            // See CR 614.1d: "Continuous effects that read ‘[This permanent] enters . . .’
            // or ‘[Objects] enter [the battlefield] . . .’ are replacement effects."
            entry.tapped = true;
        }
    }
    Ok((entry, attacks))
}

/// `entry` with the counters that cards in graveyards give the object in `slot` as it enters, as
/// "As long as this card is in your graveyard, each Human creature you control enters with an
/// additional +1/+1 counter on it" does. See [CR 113.6b]: "An ability that states which zones it
/// functions in functions only from those zones." It is asked of the object as it would exist on
/// the battlefield, as [`others_entering`] asks, with "you" the player in whose graveyard the card
/// is: a shared graveyard is each player's. Each such card gives its own counters. A card that
/// enters from the graveyard is still there, so its own ability counts for it. Only a game with
/// such a card ([`Capability::GraveyardEntersCounters`]) comes here.
///
/// [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a graveyard has the abilities of its face there"
)]
pub(super) fn given_from_graveyards<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    mut entry: Entry<L>,
    copied: Option<Copiable<L>>,
    controller: Seat,
) -> Result<Entry<L>, Full> {
    let as_it_enters = Entry {
        controller: Some(controller),
        ..entry
    };
    for you in s.players().in_seat_order() {
        for &card in s.graveyard(you) {
            for ability in s.definition(card).face(t).abilities {
                let Some((objects, kind, n)) = enters_with_counters(ability) else {
                    continue;
                };
                if !(ability.condition())
                    .is_none_or(|c| crate::interpret::holds_for(s, t, card, you, c))
                {
                    continue;
                }
                let words = s.words_of(card);
                if layers::entered(s, t, slot, as_it_enters, copied, |as_it_would_exist| {
                    objects.matches(as_it_would_exist, t, slot, you, &words)
                })? {
                    crate::coverage::hit(ability);
                    entry.enters_with(kind, L::Count::from(n))?;
                }
            }
        }
    }
    Ok(entry)
}

/// The ability of a permanent on the battlefield that has the object in `slot` enter untapped,
/// if one does: "Lands you control enter untapped." Its filter is read as [`others_entering`]
/// reads the others, and a permanent entering at the same time is not there yet, so its own
/// such ability has no effect on this one (see CR 614.12). One AND while none is there.
#[inline]
pub(super) fn enters_untapped<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
    controller: Seat,
) -> Result<Option<&'static Ability>, Full> {
    if !s
        .replacing()
        .is_some_and(|r| r.replaces(ReplacementKind::EntersUntapped))
    {
        return Ok(None);
    }
    untapping(s, t, slot, entry, copied, controller)
}

/// [`enters_untapped`] while a permanent with such an ability is on the battlefield.
#[cold]
#[inline(never)]
fn untapping<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
    controller: Seat,
) -> Result<Option<&'static Ability>, Full> {
    let enters = |_, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces:
                Replaced::Enters {
                    objects,
                    not_cast: false,
                },
            rewrite: Rewrite::EntersUntapped,
        } if a.kind() == AbilityKind::Replacement => Some(objects),
        _ => None,
    };
    let as_it_enters = Entry {
        controller: Some(controller),
        ..entry
    };
    for (p, _, a, objects) in
        super::super::replacements(s, t, ReplacementKind::EntersUntapped, enters)
    {
        if p == slot {
            continue;
        }
        let (you, words) = (s.controller(p), s.words_of(p));
        let x = s.chosen_x(t, p, objects);
        if layers::entered(s, t, slot, as_it_enters, copied, |as_it_would_exist| {
            objects.matches_x(as_it_would_exist, t, slot, you, &words, x)
        })? {
            return Ok(Some(a));
        }
    }
    Ok(None)
}

/// `n` as a number of counters, or [`Full`] past what the layout holds.
pub(super) fn count<L: Layout>(n: u32) -> Result<L::Count, Full> {
    L::Count::try_from_i64(n.into()).ok_or_else(Full::here)
}

/// Moves a creature type chosen as `slot` enters from the sink to `entry`, so that it has the
/// type where the effects of others look for one (see CR 614.12: "check the characteristics of
/// the permanent as it would exist on the battlefield").
fn take_chosen_type<L: Layout>(sink: &mut Sink<L>, slot: L::Slot, entry: &mut Entry<L>) {
    let type_chosen = |&(p, value): &(L::Slot, ChosenValue<L>)| {
        p == slot && value.kind() == ChosenKind::CreatureType
    };
    if entry.chosen_type.is_none()
        && let Some(&(_, value)) = sink.chosen.iter().find(|&of| type_chosen(of))
    {
        entry.chosen_type = Some(value);
        sink.chosen.retain(|of| !type_chosen(of));
    }
}

/// `entry` with what others give it as it enters: the tapped status and counters of permanents on
/// the battlefield ([`others_entering`]) and of lasting replacements, or untapped instead. The
/// counters are as their effects give them; [`settle_entering_counters`] changes how many.
#[cold]
#[inline(never)]
pub(super) fn given_entering<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    mut entry: Entry<L>,
    copied: Option<Copiable<L>>,
    controller: Seat,
) -> Result<Entry<L>, Full> {
    take_chosen_type(sink, slot, &mut entry);
    let attacks;
    (entry, attacks) = others_entering(s, t, sink, slot, entry, copied, controller)?;
    if attacks && entry.attacking.is_none() {
        entry.attacking = super::attacking::whom(s, sink, slot, controller)?;
    }
    if s.has_lasting_replacements() {
        entry = lasting::enters_with(s, t, sink, slot, entry, copied, controller)?;
    }
    // The player who would choose the order of an effect that taps it and one that untaps it
    // (see CR 616.1) is its controller, who has it enter untapped: the last to apply says how it
    // enters, so this one is applied after its own abilities and the other permanents'.
    if entry.tapped
        && let Some(ability) = enters_untapped(s, t, slot, entry, copied, controller)?
    {
        crate::coverage::hit(ability);
        entry.tapped = false;
    }
    Ok(entry)
}

/// Applies the replacement effects of counters to what the permanent `m` moves enters with, once
/// every choice that adds a counter is made. Entering is one event, so the counters of a kind are
/// one sum, whether the permanent's own, another permanent's or chosen for riot, devour or
/// tribute, and each effect applies to it once (see CR 614.5).
#[inline]
pub(crate) fn settle_entering_counters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    m: &mut Move<L>,
) -> Result<(), Full> {
    if super::super::may_modify_entering_counters(s, t) {
        settle(s, t, sink, m)?;
    }
    Ok(())
}

/// [`settle_entering_counters`] while something may modify counters. Each is put by an effect:
/// one a replacement effect of the permanent gives it, a planeswalker's printed loyalty, and a
/// Saga's first lore counter. The last two come from intrinsic abilities that create replacement
/// effects (see [CR 306.5b]): "A planeswalker has the intrinsic ability 'This permanent enters
/// with a number of loyalty counters on it equal to its printed loyalty number.' This ability
/// creates a replacement effect (see rule 614.1c)." And (see [CR 715.3a]): "Each Saga without
/// read ahead has the intrinsic ability 'This Saga enters with a lore counter on it.' This ability
/// creates a replacement effect (see rule 614.1c)." The rulings of a replacement limited to
/// effects double a planeswalker's loyalty, and `XMage` and Forge double a Saga's first lore
/// counter the same way.
///
/// [CR 306.5b]: https://yawgatog.com/resources/magic-rules/#R3065b
/// [CR 715.3a]: https://yawgatog.com/resources/magic-rules/#R7153a
#[cold]
#[inline(never)]
fn settle<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    m: &mut Move<L>,
) -> Result<(), Full> {
    let slot = m.slot;
    let mut waiting = if sink.copied_counters.is_empty() {
        Vec::new()
    } else {
        super::copied_counters::merge(sink, slot, &mut m.entry)?
    };
    let copied = super::selected_copy(sink, slot);
    let controller = super::entering_player(s, slot, m.entry.controller);
    let entering = super::super::Entering {
        entry: m.entry,
        copied,
        controller,
        compleated: compleated(s, t, slot, m.entry, copied)?,
    };
    let mut put = |kind: CounterKind, amount: L::Count, by: Seat| {
        if crate::continuous::rule_change::entering_cant_get_counters(s, t, slot, kind, entering)? {
            return Ok(L::Count::default());
        }
        let proposal = super::super::Counters {
            on: slot,
            kind,
            amount,
            by_effect: true,
            by,
            modular: false,
        };
        super::super::entering_counters(s, t, sink, proposal, entering)
    };
    let entry = &mut m.entry;
    for (kind, amount) in std::iter::once(&mut entry.counters)
        .chain(&mut entry.additional)
        .flatten()
    {
        match entry.tribute {
            Tribute::Paid { by, counters } if *kind == CounterKind::PlusOne => {
                // The sum is one event, so one player is named: the opponent only if all of it
                // is the tribute's (see CR 122.6a). The tribute keeps its share of the result.
                let before = *amount;
                let putter = if before == counters { by } else { controller };
                *amount = put(*kind, before, putter)?;
                let share = (amount.to_u64().saturating_mul(counters.to_u64()))
                    .checked_div(before.to_u64())
                    .unwrap_or_default();
                entry.tribute = Tribute::Paid {
                    by,
                    counters: L::Count::try_from_u64(share).ok_or(Full::here())?,
                };
            }
            Tribute::NotPaid | Tribute::Paid { .. } => *amount = put(*kind, *amount, controller)?,
        }
    }
    for (kind, amount, _) in &mut waiting {
        *amount = put(*kind, *amount, controller)?;
    }
    if entry.saga_lore > L::Count::default() {
        entry.saga_lore = put(CounterKind::Lore, entry.saga_lore, controller)?;
    }
    let waiting = waiting
        .into_iter()
        .map(|(kind, amount, of_copy)| (slot, kind, amount, of_copy));
    sink.copied_counters.extend(waiting);
    Ok(())
}

/// The compleated ability of the object in `slot` and how many fewer loyalty counters it enters
/// with, if life was paid for Phyrexian symbols of its spell (see CR 702.150a): one more
/// replacement of them, whose place among the others its controller chooses.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
fn compleated<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
) -> Result<Option<(ObjectAbility, u8)>, Full> {
    let paid = s.phyrexian_life_paid(slot);
    if paid == 0 {
        return Ok(None);
    }
    let face = super::entering_values(s, t, slot, entry, copied).face(t);
    let Some(n) = (0u8..).zip(face.abilities).find_map(|(n, a)| {
        let r = a.replacement()?;
        (r.replaces == Replaced::ThisEnters && r.rewrite == Rewrite::Compleated).then_some(n)
    }) else {
        return Ok(None);
    };
    let lost = layers::lost_entering(s, t, slot, entry, face, copied)?;
    Ok((!lost.contains(crate::card::AbilityIx::new(n))).then(|| (ObjectAbility::own(n), 2 * paid)))
}

/// [`CounterEffect::EntersWithAdditional`](vellum_card::CounterEffect::EntersWithAdditional): "that creature
/// enters with an additional [kind] counter on it", about a spell still on the stack. The
/// number is fixed now (see CR 608.2h), and the effect ends as the spell leaves the stack
/// ([`State::entry_counters`]). A spell that has left the stack, or a number of zero, gives
/// nothing.
#[cold]
#[inline(never)]
pub(crate) fn enters_with_additional<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spells: Objects,
    kind: CounterKind,
    count: Amount,
) -> Result<Outcome<L>, Full> {
    let spells = run.scene().objects(spells);
    let n = run.scene().amount(count)?;
    if n <= L::Count::ZERO {
        return Ok(Outcome::NOTHING);
    }
    let mut affected = Bitboard::EMPTY;
    for &slot in run.in_game_order(spells)?.iter() {
        let Some(spell) = run.state().spell(run.state().object_ref(slot)) else {
            continue;
        };
        let (game, resolution) = run.resolving();
        let effect = Continuous::EntersWith(spell, kind, n);
        crate::continuous::start(game, resolution, effect, Duration::Indefinite)?;
        affected.insert(slot);
    }
    Ok(Outcome::acted_on(run.state(), affected))
}

/// The counters that the rider of the mana restriction `id` gives the permanent that the spell in
/// `slot`, cast by `controller`, is becoming ([`Rider::EntersWithCountersBy`]). The number is read
/// now, once the cast that the mana paid for has been counted.
#[cold]
#[inline(never)]
pub(super) fn ridden_counters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    controller: Seat,
    id: RestrictionId,
) -> Result<(CounterKind, L::Count), Full> {
    let Some(Rider::EntersWithCountersBy {
        counter, amount, ..
    }) = t.restriction(id).rider
    else {
        unreachable!("only such a rider starts the effect");
    };
    let n = crate::interpret::amount_for(s, t, slot, controller, *amount)?;
    let n = L::Count::try_from_u64(n.into()).ok_or(Full::here())?;
    Ok((counter, n))
}

/// The number of colors actually spent to cast the spell in this slot (see CR 702.44a):
/// "for each color of mana spent to cast it." Zero if it was not cast.
pub(super) fn cast_colors<L: Layout>(s: &State<L>, slot: L::Slot) -> u8 {
    u8::try_from(s.colors_spent_on(slot).count_ones()).expect("a mana color mask is one byte")
}

/// Sunburst's counters for the object in `slot` entering with `face` (see CR 702.44a): +1/+1
/// counters if its face is a creature's or another permanent makes it one as it enters, and charge counters otherwise, one for each color of
/// mana spent on the spell still in that slot. `None` with no color spent.
#[cold]
#[inline(never)]
pub(super) fn sunburst<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    face: &vellum_card::Face,
    entry: &Entry<L>,
) -> Option<(CounterKind, L::Count)> {
    let kind = if face.types.contains(vellum_card::Types::CREATURE) || entry.enters_as_a_creature()
    {
        CounterKind::PlusOne
    } else {
        CounterKind::Charge
    };
    let colors = cast_colors(s, slot);
    (colors > 0).then(|| (kind, colors.into()))
}

/// Applies static replacement abilities granted to the spell in `slot` while it was on the stack
/// (see CR 400.7a), such as bloodthirst granted by Bloodlord of Vaasgoth. Only objects entering
/// from the stack carry spell grants; multiple instances apply independently (see CR 702.54a and
/// see CR 702.44d). Sunburst given to a spell reads what the permanent enters as, a copy
/// included, as printed sunburst does.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
pub(super) fn spell_grants<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    controller: Seat,
    entry: &mut Entry<L>,
    copied: Option<Copiable<L>>,
) -> Result<(), Full> {
    if s.object(slot).zone() != crate::state::Zone::Stack {
        return Ok(());
    }
    for grant in s.resolved_card_grants(slot) {
        let ability = grant.ability(t);
        let Some(replacement) = ability.replacement() else {
            continue;
        };
        if replacement.replaces != Replaced::ThisEnters {
            continue;
        }
        if ability.condition().is_some()
            && !super::condition::holds(s, t, slot, controller, entry, ability)
        {
            continue;
        }
        let counters =
            if let Rewrite::EntersWithCounters(kind, &Amount::Fixed(n)) = replacement.rewrite {
                Some((kind, n.into()))
            } else if replacement.rewrite == Rewrite::Sunburst {
                let values = super::entering_values(s, t, slot, *entry, copied);
                sunburst(s, slot, values.face(t), entry)
            } else {
                None
            };
        let Some((kind, n)) = counters else {
            continue;
        };
        entry.enters_with(kind, n)?;
        crate::coverage::hit(ability);
    }
    Ok(())
}

/// The counters that the abilities given by copy exceptions have the object in `slot` enter with
/// (see CR 707.9a), as Flesh Duplicate's copy enters with three time counters for the vanishing it
/// gains. An effect that would take the ability from the permanent on the battlefield, such as
/// "Creatures lose all abilities", keeps it from applying (see CR 614.12). `copied` is what the
/// object chose to enter as a copy of. A token that is a copy already has its values.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face that lists the copy exception (see CR 707.9a)"
)]
pub(super) fn given_by_exceptions<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: &mut Entry<L>,
    copied: Option<Copiable<L>>,
) -> Result<(), Full> {
    let arriving = *entry;
    for (card, face, grant) in
        super::entering_values(s, t, slot, arriving, copied).given_abilities(t)
    {
        let ability = &t.def(card).face(face).grants[grant.index()];
        if !vellum_kernel::listener::enters_with_fixed_counters(ability) {
            continue;
        }
        let Some(&Replacement {
            rewrite: Rewrite::EntersWithCounters(kind, &Amount::Fixed(n)),
            ..
        }) = ability.replacement()
        else {
            continue;
        };
        let has = layers::entered(s, t, slot, arriving, copied, |would| {
            would
                .abilities(t, slot)
                .any(|(_, a)| core::ptr::eq(a, ability))
        })?;
        if has {
            entry.enters_with(kind, n.into())?;
            crate::coverage::hit(ability);
        }
    }
    Ok(())
}

/// The counters that the abilities other permanents would grant the object in `slot` have it enter
/// with, as "Other nontoken artifact creatures you control have modular 1" gives an entering one a
/// +1/+1 counter (see [CR 614.12]): "check the characteristics of the permanent as it would exist
/// on the battlefield, taking into account ... continuous effects that already exist and would
/// apply to the permanent". Each grant gives its own (see [CR 702.43b]): "If a creature has multiple
/// instances of modular, each one works separately." An ability that a copy exception gives is
/// among the grants too, and [`given_by_exceptions`] has applied it.
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
/// [CR 702.43b]: https://yawgatog.com/resources/magic-rules/#R70243b
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face that lists the copy exception (see CR 707.9a)"
)]
pub(super) fn given_by_grants<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: &mut Entry<L>,
    copied: Option<Copiable<L>>,
) -> Result<(), Full> {
    let arriving = *entry;
    let values = super::entering_values(s, t, slot, arriving, copied);
    let by_exception = |ability: &Ability| {
        values.given_abilities(t).any(|(card, face, grant)| {
            let given = &t.def(card).face(face).grants[grant.index()];
            core::ptr::eq(ability, given)
        })
    };
    layers::entered(s, t, slot, arriving, copied, |entered| {
        for (_, ability) in entered.granted_abilities(t, slot) {
            if vellum_kernel::listener::enters_with_fixed_counters(ability)
                && !by_exception(ability)
                && let Some(&Replacement {
                    rewrite: Rewrite::EntersWithCounters(kind, &Amount::Fixed(n)),
                    ..
                }) = ability.replacement()
            {
                entry.enters_with(kind, n.into())?;
                crate::coverage::hit(ability);
            }
        }
        Ok(())
    })?
}

/// Gives the permanent that just arrived the creature types `gained`, for as long as it stays
/// on the battlefield, as `changed_as_entered` does its changes: it is never there without them
/// (see CR 614.12).
#[cold]
#[inline(never)]
pub(crate) fn gained_types<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permanent: vellum_kernel::reference::Permanent<L>,
    gained: impl IntoIterator<Item = Option<vellum_card::Subtype>>,
) -> Result<(), Full> {
    let slot = permanent.slot();
    let (card, _) = s.definition(slot).record(t);
    for subtype in gained.into_iter().flatten() {
        let one = s.permanents_in(Bitboard::single(slot));
        s.start_effect_on_set(
            card,
            one,
            &[vellum_kernel::effects::LayerChange::AddSubtype(subtype)],
            vellum_kernel::store::Duration::Indefinite,
        )?;
    }
    Ok(())
}
