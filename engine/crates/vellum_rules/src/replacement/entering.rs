//! Replacement effects that modify how a permanent enters the battlefield ([CR 614.12]): "Some
//! replacement effects modify how a permanent enters the battlefield. ... To determine which
//! replacement effects apply and how they apply, check the characteristics of the permanent as
//! it would exist on the battlefield".
//!
//! An entering object meets them in this order, each read for it as it would exist there: the
//! choice of a permanent to enter as a copy of ([`copy_to_enter`]), the static abilities of
//! permanents already on the battlefield that send it elsewhere ([`entering_destinations`]),
//! then its own abilities that change how it enters ([`entering`]). A land being played can bring its
//! controller's answer to a life payment ([`life_to_enter`]) or a choice ([`chosen_to_enter`]).
//!
//! Implements: CR 614.12, CR 702.44a, CR 702.44b, CR 702.150a
//!
//! [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412

pub(super) mod as_enters;
mod attacking;
mod choose;
mod condition;
mod control;
mod controlled;
pub(super) mod copied_counters;
mod copying;
mod exiled_pair;
mod named_copies;
pub(super) mod others;
pub(crate) use attacking::tokens_choose_whom;
pub(crate) use choose::player as choose_player;
pub(super) use choose::remember_permanents;
pub(super) use control::entering_as;
pub(crate) use control::takers_may_ask;
pub(crate) use controlled::{controls_at_least, few_other_lands};
pub(crate) use copying::{copy_question, shown_with_face, values_copied};
pub(crate) use named_copies::{enters_as_named_copy, tokens_enter_as_named_copy};
pub(crate) use others::{enters_with_additional, gained_types};

use vellum_card::{Amount, ChosenKind, Filter, Objects};
use vellum_kernel::chosen::{ANOTHER, ChosenValue};
use vellum_kernel::effects::enters_with::EntryCounters;
use vellum_kernel::event::EnteringCopy;
use vellum_kernel::query::Copiable;

use super::entry_choice::chosen_counters;
use super::{Move, Source, answer, replacements};

use crate::card::{Ability, AbilityIx, AbilityKind, ObjectAbility, Replaced, Replacement, Rewrite};
use crate::continuous::layers;
use crate::decision::Opt;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::catalog;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{CountersIf, Entry, Preparation, ReplacementKind, Sink};
use crate::state::{AbilityMask, CounterKind, State, Zone};
use crate::table::{Capability, GameTable};

/// Offers to `add` each static ability of a permanent that replaces the object of `proposal`
/// entering the battlefield as its `entry` says and with the chosen copy applied, with the zone
/// it goes to instead, in battlefield order: "If a nontoken creature would enter and it
/// wasn't cast, exile it instead." The filter uses the permanent's controller and the
/// entering object's characteristics as it would exist on the battlefield ([CR 614.12]):
/// "To determine which replacement effects apply and how they apply, check the characteristics
/// of the permanent as it would exist on the battlefield". An enchantment that another effect
/// would make a creature there is a creature. The replacement comes from a permanent already
/// on the battlefield. A permanent entering cannot use such an ability on itself or another
/// object entering with it.
///
/// The state as it would be with the object entered is made only for an ability left to ask
/// ([`layers::entered`]); [`Full`] if making it, or `add`, ran out of room.
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
pub(super) fn entering_destinations<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    proposal: &Move<L>,
    copied: Option<Copiable<L>>,
    mut add: impl FnMut(Source<L::Slot>, Zone) -> Result<(), Full>,
) -> Result<(), Full> {
    let Move {
        slot, entry, cast, ..
    } = *proposal;
    let enters = |_, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::Enters { objects, not_cast },
            rewrite: Rewrite::ToZone(instead),
        } if a.kind() == AbilityKind::Replacement && !(not_cast && cast) => {
            Some((objects, instead))
        }
        _ => None,
    };
    for (p, ability, a, (objects, instead)) in replacements(s, t, ReplacementKind::Move, enters) {
        let (controller, words) = (s.controller(p), s.words_of(p));
        let passes = layers::entered(s, t, slot, entry, copied, |as_it_would_exist| {
            objects.matches(as_it_would_exist, t, slot, controller, &words)
        })?;
        if !passes {
            continue;
        }
        crate::coverage::hit(a);
        add(Source::Ability(p, ability), instead)?;
    }
    Ok(())
}

/// Applies the permanent's remaining entry replacements (CR 614.12). These effects
/// "check the characteristics of the permanent as it would exist on the battlefield",
/// including any copy already chosen for the move ([`copy_to_enter`]).
/// One it would not have there does not apply ([`layers::lost_entering`]): under an effect
/// that makes nonbasic lands Mountains, a land that would enter tapped unless its controller
/// paid life enters untapped, and no life is paid. Each changes only how it enters and none
/// conflicts with another, so each applies in turn. A choice one requires is made here, before
/// the permanent enters ([CR 614.12a]): "If a replacement effect that modifies how a permanent
/// enters the battlefield requires a choice, that choice is made before the permanent enters
/// the battlefield." Then the planeswalker's intrinsic one
/// (see [CR 306.5b]): "A planeswalker has the intrinsic ability 'This permanent enters with a
/// number of loyalty counters on it equal to its printed loyalty number.'"
///
/// [CR 306.5b]: https://yawgatog.com/resources/magic-rules/#R3065b
/// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
/// The player a card enters the battlefield under, as its entering replacements and the
/// questions they ask read it: the controller the move names, or else its owner (see
/// [CR 110.2]): "A permanent's owner is the same as the owner of the card that represents it
/// (unless it's a token; see rule 111.2). A permanent's controller is, by default, the player
/// under whose control it entered the battlefield."
///
/// # Panics
///
/// For a card in a shared library or graveyard that no player has claimed. The zone-change
/// pipeline claims each such card for its taker before it prepares the move
/// (`event::shared::claim_taken`), so every card entering from a shared zone has an owner.
///
/// [CR 110.2]: https://yawgatog.com/resources/magic-rules/#R1102
pub(crate) fn entering_player<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    controller: Option<Seat>,
) -> Seat {
    controller
        .or_else(|| s.object(slot).owner())
        .expect("a card entering from a shared zone was claimed for its taker")
}

#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
#[allow(
    clippy::too_many_lines,
    reason = "one exhaustive match, a line per rewrite of entering"
)]
pub(super) fn entering<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    mut entry: Entry<L>,
    taken: Option<copying::Taken<L>>,
) -> Result<Entry<L>, Full> {
    // A meld card enters as the combined back face the meld instruction gave it, which is no
    // choice of its own (see CR 713.6: "those cards enter the battlefield as a single permanent
    // with their back faces up"), so it gets that face's loyalty counters and replacements.
    // An object that enters face down has the characteristics of that, whatever it copies (see
    // CR 708.10).
    let face_down = entry.face.is_face_down();
    let copied = (taken.map(|(values, _)| values))
        .or_else(|| selected_copy(sink, slot))
        .filter(|_| !face_down);
    let controller = entering_player(s, slot, entry.controller);
    if let Some(asked) = entry.counters_if {
        entry = counters_if(s, t, slot, entry, copied, controller, asked)?;
    }
    let values = entering_values(s, t, slot, entry, copied);
    let face = values.face(t);
    // Found at the first replacement of entering: most permanents have none.
    let mut lost = None;
    // The ability by which it enters with fewer loyalty counters, and how many fewer.
    let mut compleated = None;
    for (ability, n) in face.abilities.iter().zip(0..) {
        let Some(replacement) = ability.replacement() else {
            continue;
        };
        if replacement.replaces != Replaced::ThisEnters {
            continue;
        }
        let lost = match lost {
            Some(lost) => lost,
            None => *lost.insert(layers::lost_entering(s, t, slot, entry, face, copied)?),
        };
        if lost.contains(AbilityIx::new(n)) {
            continue;
        }
        // Check bloodthirst's "If an opponent was dealt damage this turn" as it enters (see CR 702.54a).
        if ability.condition().is_some()
            && !condition::holds(s, t, slot, controller, &entry, ability)
        {
            continue;
        }
        match replacement.rewrite {
            Rewrite::EntersTapped => entry.tapped = true,
            Rewrite::NoteLifeTotal => entry.noted_life = Some(s.player(controller).life()),
            // See CR 723.3a: "Some spells and abilities cause a permanent with a prepare
            // spell to become prepared or state that a permanent enters prepared."
            Rewrite::EntersPrepared => entry.preparation = Preparation::Prepared,
            // It becomes day as the permanent arrives ([`super::event::arrive`]).
            Rewrite::BecomesDay => entry.time_of_day = Some(vellum_card::TimeOfDay::Day),
            Rewrite::EntersTappedUnlessFewLands(n) => {
                if !few_other_lands(s, controller, n) {
                    entry.tapped = true;
                }
            }
            Rewrite::EntersTappedUnlessYouControl(n, filter) => {
                if !controls_at_least(s, t, controller, n, filter) {
                    entry.tapped = true;
                }
            }
            // CR 614.1c: "Effects that read ... 'As [this permanent] enters . . . ' ... are
            // replacement effects."
            Rewrite::EntersTappedUnlessRevealOrControl(_)
            | Rewrite::EntersTappedUnlessReveal(_) => {
                entry.tapped |= !super::entry_choice::shown(s, t, sink, slot, controller, replacement.rewrite)?;
            }
            Rewrite::RevealOrControlCounter {
                filter,
                kind,
                count,
            } => {
                if controls_at_least(s, t, controller, 1, filter)
                    || super::entry_choice::revealed_to_enter(s, t, sink, slot, controller, filter)?
                {
                    entry.enters_with(kind, count.into())?;
                }
            }
            Rewrite::EntersTappedUnlessPayLife(life) => {
                entry.tapped |= !super::paid_entry::pay_life(s, t, sink, slot, entry, controller, life)?;
            }
            Rewrite::EnterTappedForCounters(kind, count) => {
                entry.tapped |= super::paid_entry::enter_tapped_for_counters(
                    s, t, sink, slot, controller, kind, count,
                )?;
            }
            // CR 614.1c: "Effects that read '[This permanent] enters with . . . ,' ... are
            // replacement effects." X is its spell's, which a permanent that was not cast
            // enters with as zero (see CR 107.3m).
            Rewrite::EntersWithCounters(kind, Amount::X) => {
                entry.enters_with(kind, entry.x)?;
            }
            // "Twice X +1/+1 counters", "a number of stun counters equal to three minus X".
            Rewrite::EntersWithCounters(
                kind,
                &amount @ (Amount::Times(_, Amount::X)
                | Amount::Difference(Amount::Fixed(_), Amount::X)),
            ) => {
                entry.enters_with(kind, as_enters::multiple::<L>(amount, entry.x)?)?;
            }
            Rewrite::EntersWithCounters(kind, &Amount::Fixed(n)) => {
                entry.enters_with(kind, n.into())?;
            }
            Rewrite::EntersWithCountersAnd(kind, &Amount::Fixed(n), keywords) => {
                entry.enters_with(kind, n.into())?;
                entry.otherwise = entry.otherwise.union(keywords);
            }
            // Like sunburst, count the colors spent on the entering spell (see CR 702.44a:
            // "for each color of mana spent to cast it"). The ability specifies the counter kind.
            Rewrite::EntersWithCounters(kind, Amount::ColorsSpent) => {
                entry.enters_with(kind, others::cast_colors(s, slot).into())?;
            }
            // "Two +1/+1 counters on it for each time it was kicked": what the spell still in
            // this slot remembers of its kicker payments (see CR 702.33d).
            Rewrite::EntersWithCounters(
                kind,
                &amount @ (Amount::TimesKicked | Amount::Times(_, Amount::TimesKicked)),
            ) => {
                let kicks = crate::casting::entering_kicks(s, slot, entry.paid);
                entry.enters_with(kind, as_enters::multiple::<L>(amount, kicks)?)?;
            }
            // "Two +1/+1 counters on it for each creature sacrificed this way": what the spell still
            // in this slot remembers ([`State::sacrificed_for`]).
            Rewrite::EntersWithCounters(
                kind,
                &amount @ (Amount::SacrificedForSpell | Amount::Times(_, Amount::SacrificedForSpell)),
            ) => {
                entry.enters_with(kind, as_enters::multiple::<L>(amount, s.sacrificed_for(slot))?)?;
            }
            Rewrite::EntersWithCounters(kind, Amount::ManaValue(Objects::Paid(_))) => {
                entry.enters_with(kind, entry.returned)?;
            }
            // "For each land that entered ... this turn" and "for each other creature ... you
            // control" count before the permanent enters, so it is never one of them, and
            // permanents entering with it are not counted (CR 614.12). "The greatest power among
            // other creatures you control" is read then too. "Of the chosen type" reads the value
            // chosen above, which waits in the sink. A count of cards in exile or of different
            // mana costs in a graveyard counts the card itself if it enters from there.
            Rewrite::EntersWithCounters(
                kind,
                &amount @ (Amount::Tally(..)
                | Amount::PlayersWithMore(..)
                | Amount::PlayersWho(..)
                | Amount::Greatest(..)
                | Amount::Least(..)
                // Count the battlefield before this permanent enters, including when
                // comparing players' counts. A product can also count pairs of mana spent.
                | Amount::Most(..)
                | Amount::Times(..)
                | Amount::Plus(..)
                | Amount::Sum(..)
                // "Each other spell cast this turn": one less if this permanent's was cast.
                | Amount::If { .. }
                | Amount::DividedBy { .. }
                | Amount::Distinct(..)
                // A life total below zero counts as none (see CR 107.1b).
                | Amount::Life(_)
                | Amount::Toughness(
                    Objects::All {
                        zone: vellum_card::Zone::Battlefield,
                        ..
                    }
                    | Objects::Other(Objects::All {
                        zone: vellum_card::Zone::Battlefield,
                        ..
                    }),
                )
                | Amount::Counters(Objects::All { .. }, _)
                | Amount::Count(
                    Objects::All {
                        zone: vellum_card::Zone::Battlefield | vellum_card::Zone::Graveyard,
                        ..
                    }
                    | Objects::Other(Objects::All {
                        zone: vellum_card::Zone::Battlefield,
                        ..
                    })
                    | Objects::InZoneOf {
                        zone: vellum_card::Zone::Graveyard | vellum_card::Zone::Hand,
                        ..
                    },
                )),
            ) => {
                let chosen =
                    (sink.chosen.iter()).find_map(|&(p, value)| (p == slot).then_some(value));
                let n =
                    crate::interpret::amount_for_chosen(s, t, slot, controller, amount, chosen)?;
                entry.enters_with(kind, others::count::<L>(n)?)?;
            }
            // The mana spent on the spell still in this slot, or none if none was cast.
            Rewrite::EntersWithCounters(kind, Amount::ManaSpent(Objects::This)) => {
                entry.enters_with(kind, others::count::<L>(entry.mana_spent)?)?;
            }
            Rewrite::EntersWithCounters(kind, &amount) => {
                entry.enters_with(kind, exiled_to_pay(s, t, slot, amount)?.into())?;
            }
            // CR 702.44a: "If this object is entering as a creature, ignoring any
            // type-changing effects that would affect it, it enters with a +1/+1 counter on it
            // for each color of mana spent to cast it. Otherwise, it enters with a charge
            // counter on it for each color of mana spent to cast it." The colors are the memo of
            // the spell still in this slot, which only a cast spell has, so a permanent put onto
            // the battlefield another way, or a token copy, counts none (CR 702.44b: "Sunburst
            // adds counters only if the object with sunburst is entering the battlefield from
            // the stack as a resolving spell").
            Rewrite::Sunburst => {
                if let Some((kind, n)) = others::sunburst(s, slot, face) {
                    entry.enters_with(kind, n)?;
                }
            }
            // CR 702.150a: "If this permanent would enter with one or more loyalty counters on it
            // and the player who cast it chose to pay life for any part of its cost represented by
            // Phyrexian mana symbols, it instead enters the battlefield with that many loyalty
            // counters minus two for each of those mana symbols." It is applied to the counters
            // below. The life is the memo of the spell still in this slot, so a permanent that
            // nobody cast enters with all of its loyalty.
            Rewrite::Compleated => {
                let paid = s.phyrexian_life_paid(slot);
                if paid > 0 {
                    compleated = Some((ObjectAbility::own(n), 2 * paid));
                }
            }
            Rewrite::Choose(ChosenKind::Anchor, _) => {
                let word = choose::anchor(s, t, sink, slot, controller, face)?;
                sink.chosen.push((slot, word))?;
            }
            Rewrite::Choose(kind, among) => choose(s, t, sink, slot, controller, (kind, among))?,
            Rewrite::ChooseByOpponent(kind) => {
                choose::by_opponent(s, t, sink, slot, controller, kind)?;
            }
            Rewrite::ChooseRandomNumber { min, max } => {
                let n = crate::chance::random_number(s, sink, controller, min, max)?;
                let chosen = u8::try_from(n).unwrap_or(u8::MAX);
                sink.chosen.push((slot, ChosenValue::Number(chosen)))?;
            }
            Rewrite::LookAtHand(_) => choose::look_at_hand(s, sink, slot, controller)?,
            Rewrite::NameFromHands(_, among) => {
                choose::name_from_hands(s, t, sink, slot, controller, among)?;
            }
            Rewrite::ChoosePermanent { among, optional } => {
                choose::permanent(s, t, sink, slot, controller, (among, optional))?;
            }
            // It changes how the permanent enters, so what an effect would have it enter attached to
            // gives way to the one chosen.
            Rewrite::EntersAttachedToChosen(among) => {
                if let Some(host) = choose::host(s, t, sink, slot, controller, (entry, copied), among)? {
                    entry.attach = Some(vellum_kernel::Attachment::Object(host));
                }
            }
            Rewrite::PutCounterOnControlled { among, .. } => {
                choose::controlled(s, t, sink, slot, controller, among)?;
            }
            Rewrite::EntersWithChoiceOfCounters(kinds) => {
                chosen_counters(s, sink, slot, &mut entry, controller, kinds, 1)?;
            }
            Rewrite::EntersWithCounterChoice { kinds, count } => {
                chosen_counters(s, sink, slot, &mut entry, controller, kinds, count)?;
            }
            Rewrite::Also => {
                let kicks = crate::casting::entering_kicks(s, slot, entry.paid);
                as_enters::also(s, t, sink, slot, controller, (ability, kicks))?;
            }
            // `EntersUnderChosenOpponent`, `EntersAsForm` and `EntersAsFlippedForm` are applied before these ([`copying::entering_copy`]), after `EnterAsCopy`.
            // `EnterAsCopy` is applied first ([`copy_to_enter`]), a copied one of another
            // ability among them (see CR 616.1f). `EntersUnless`
            // and `Devour` are applied last, by whatever moves the permanent, which can pay
            // its cost or sacrifice what it devours ([`super::paying_to_enter`]). The card table holds no other rewrite of entering.
            Rewrite::EnterAsCopy { .. }
            | Rewrite::EnterAsCopyWithCounter { .. }
            | Rewrite::EnterAsCopyWithCounters { .. }
            | Rewrite::CopyOneExilePair { .. }
            | Rewrite::EnterAsCopyWithCopiedCounters { .. }
            | Rewrite::EntersAsFlippedForm(_)
            | Rewrite::EntersAsForm(_)
            | Rewrite::EntersUnless { .. }
            | Rewrite::ForEach { .. }
            | Rewrite::Tribute(_)
            | Rewrite::EntersUnderChosenOpponent
            | Rewrite::EntersUnder(_)
            | Rewrite::MayAddCounter { .. }
            | Rewrite::EntersUntapped
            | Rewrite::PlusToken(_)
            | Rewrite::PlusTokenTo(..)
            | Rewrite::PlusTokenEach(_)
            | Rewrite::ReplaceWithTokens(_)
            | Rewrite::WinFlips
            | Rewrite::FlipTwoIgnoreOne
            | Rewrite::AdditionalVillainousChoice
            | Rewrite::ExtraDieIgnoreLowest
            | Rewrite::AttachToChosenPlayer
            | Rewrite::BecomeCopyOf { .. }
            | Rewrite::ScryFirst(_)
            | Rewrite::DrawFirst(_)
            | Rewrite::None
            | Rewrite::ToZone(_)
            | Rewrite::ToZoneWithCounter(..)
            | Rewrite::ToZoneWithCounters(..)
            | Rewrite::ExileLinked
            | Rewrite::ExileThenTrigger(_)
            | Rewrite::Instead
            | Rewrite::MayInstead
            | Rewrite::ToLibraryBottom
            | Rewrite::MayToLibraryTop
            | Rewrite::Dredge(_)
            | Rewrite::ReturnToBattlefield
            | Rewrite::MaySkipTurnToUntap
            | Rewrite::SkipExtraTurn
            | Rewrite::ExileAndTakeTurn
            | Rewrite::RemoveCounterToUntap(_)
            | Rewrite::Multiply(_)
            | Rewrite::Madness
            | Rewrite::RevealAndPutOnBottom
            | Rewrite::RevealAndShuffleIntoLibrary
            | Rewrite::DealtTo(_)
            | Rewrite::RedirectNext { .. }
            | Rewrite::RedirectNextEvent { .. }
            | Rewrite::RedirectAllFrom { .. }
            | Rewrite::RedirectNextToController
            | Rewrite::SetDamage(_)
            | Rewrite::MultiplyNext { .. }
            | Rewrite::PreventAll
            | Rewrite::PreventAndAddCounters(_)
            | Rewrite::PreventAndPutCounter(_)
            | Rewrite::PreventAndRemoveOneCounter(_)
            | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
            | Rewrite::InsteadDamagedPlayerMills
            | Rewrite::CountersOnThisAndDamagedPlayerMills(_)
            | Rewrite::DestroyInsteadOnce
            | Rewrite::InsteadSacrificePermanents
            | Rewrite::DealAndClearPriorDamage
            | Rewrite::PreventAndRemoveCounters(..)
            | Rewrite::PreventAndRemoveUpTo(_)
            | Rewrite::PreventRemoveAndCreateTokens(..)
            | Rewrite::PreventAndTrigger(_)
            | Rewrite::PreventAndMill(_)
            | Rewrite::MayCreateInstead(_)
            | Rewrite::CreateInstead(_)
            | Rewrite::PreventAndMillTimes { .. }
            | Rewrite::PreventAndBothDrawHalf
            | Rewrite::PreventAndSourceControllerDraws
            | Rewrite::Regenerate
            | Rewrite::PreventHalfRoundedUp
            | Rewrite::PreventAndExileTop
            | Rewrite::ExileGraveyardOrLose
            | Rewrite::PreventAndExileFromGraveyard
            | Rewrite::PreventAndGainLife
            | Rewrite::PreventAndAddCountersToDamaged(_)
            | Rewrite::PreventAndCreateTokens(_)
            | Rewrite::ExileAndMayPlayFree
            | Rewrite::LeaveOneLoyalty
            | Rewrite::Prevent(_)
            | Rewrite::PreventCounted(_)
            | Rewrite::PreventCountedPerSource(_)
            | Rewrite::MayPreventCounted(_)
            | Rewrite::PreventAllBut(_)
            | Rewrite::CreateUnder(_)
            | Rewrite::HalveRoundedDown
            | Rewrite::EnterAsCopyOf(_)
            | Rewrite::DamageLifeFloor(_)
            | Rewrite::Minus(_)
            | Rewrite::AsCounters(_)
            | Rewrite::AsCountersOnThis(_)
            | Rewrite::SearchTop(_)
            | Rewrite::MayRevealToLibraryTop
            | Rewrite::PlusAmount(_)
            | Rewrite::AtLeast(_)
            | Rewrite::Plus(_)
            | Rewrite::ExileSourceAndSetLife(_)
            | Rewrite::TransformAndSetLifeOrLose(_)
            | Rewrite::DrawInstead
            | Rewrite::LoseThatMuchLife
            | Rewrite::GainNoLife
            | Rewrite::OneThenChangeRule
            // What other permanents enter with: [`others`] reads it.
            | Rewrite::EntersTappedAndAttacking
            | Rewrite::EntersWithCountersAs(..)
            | Rewrite::EntersWithCountersAnd(..)
            | Rewrite::MayCreateCopiesOf(_) => continue,
        }
        crate::coverage::hit(ability);
    }
    if face.loyalty.is_some() || face.loyalty_x {
        // A starting loyalty of 0 is no counter at all (see CR 306.5b).
        let count = starting_loyalty(t, values, face, entry.x);
        if !vellum_kernel::Number::is_zero(count) {
            entry.enters_with(CounterKind::Loyalty, count)?;
        }
    } else if t.can(Capability::Battles) {
        crate::combat::battles::defense_entering::<L>(face, &mut entry)?;
    }
    if t.can(Capability::Saga) {
        crate::saga::entering(s, t, sink, (slot, controller), &mut entry, copied)?;
    }
    if t.can(Capability::CastsFromGraveyard)
        && let Some(kind) = crate::casting::counter_entering(s, t, slot)
    {
        entry.enters_with(kind, L::Count::from(1))?;
    }
    // The counters a resolved effect gave this spell, each a replacement effect (CR 614.1c) that
    // modifies how the permanent enters. The spell is still in this slot, and an object that
    // is no spell has none.
    for counters in s.entry_counters(s.object_ref(slot)) {
        let (kind, n) = match counters {
            EntryCounters::Fixed(kind, n) => (kind, n),
            EntryCounters::By(id) => others::ridden_counters(s, t, slot, controller, id)?,
        };
        entry.enters_with(kind, n)?;
    }
    crate::casting::pay_more_for_counters::entering_counters(s, t, slot, &mut entry)?;
    if s.replacing()
        .is_some_and(|r| r.replaces(super::event::ReplacementKind::EntersWithType))
    {
        others::give_types(s, t, slot, &mut entry, copied, controller)?;
    }
    if t.can(Capability::GraveyardEntersCounters) {
        entry = others::given_from_graveyards(s, t, slot, entry, copied, controller)?;
    }
    if s.resolved_card_grants(slot).next().is_some() {
        others::spell_grants(s, t, slot, controller, &mut entry, copied)?;
    }
    if super::may_modify_entering_counters(s, t) {
        entry = others::given_entering(s, t, sink, slot, entry, copied, controller)?;
    } else if let Some((_, fewer)) = compleated {
        entry.fewer_loyalty(fewer);
    }
    if let Some((values, duration)) = taken {
        // A meld that an effect has enter as a copy of something else is that copy.
        sink.copies.retain(|copy| copy.copier != slot);
        sink.copies.push(EnteringCopy {
            copier: slot,
            original_face: entry.face,
            values,
            duration,
        })?;
        if !face_down {
            entry.face = values.record(t).1;
        }
    }
    if t.can(Capability::DayNight) {
        crate::turn::day_night::entering(s, t, slot, &mut entry, copied.is_some());
    }
    Ok(entry)
}

/// `entry` without the counters an effect gives the permanent only if it is of some type
/// ([`Entry::counters_if`]), unless it would be one. See [CR 614.12]: "check the
/// characteristics of the permanent as it would exist on the battlefield, taking into account
/// replacement effects that have already modified how it enters the battlefield (see rule
/// 616.1), continuous effects from the permanent’s own static abilities that would apply to it
/// once it’s on the battlefield". So a card that is a creature card only outside the
/// battlefield gets none, and neither does a God whose controller's devotion is too low.
///
/// It runs before any other counter is added to `entry`, so it takes away only that effect's.
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
#[cold]
#[inline(never)]
fn counters_if<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
    controller: Seat,
    asked: CountersIf,
) -> Result<Entry<L>, Full> {
    let without = Entry {
        counters: None,
        additional: Default::default(),
        counters_if: None,
        ..entry
    };
    let as_it_enters = Entry {
        controller: Some(controller),
        ..without
    };
    let would_be = layers::entering::as_it_would_exist(s, t, slot, as_it_enters, copied)?;
    without.with_counters_of(t, &entry, asked, &would_be)
}

/// The value of `amount`, a count of the cards exiled with the object in `slot`, as it enters
/// the battlefield. The other amounts of counters the card table accepts are read before this. The
/// object is still the spell, so the cards linked to it are the ones exiled to pay its cost,
/// which the permanent will count as exiled with it (see [CR 607.2q]): "The second ability
/// refers only to cards exiled to pay the cost of the spell that became that permanent." Only
/// a cost that pays with objects (delve) links cards to a spell, so a game without one counts
/// nothing, and an object that was not cast has nothing linked to it.
///
/// [CR 607.2q]: https://yawgatog.com/resources/magic-rules/#R6072q
#[cold]
#[inline(never)]
fn exiled_to_pay<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    amount: Amount,
) -> Result<u8, Full> {
    if !t.can(Capability::PaysWithObjects) {
        return Ok(0);
    }
    crate::interpret::amount_through(s, t, slot, amount, None)
}

/// The values an entering permanent chose to copy, before it reaches the battlefield
/// ([`copy_to_enter`]). None of one that enters face down, whose copied values show only once it
/// is turned face up.
pub(super) fn selected_copy<L: Layout>(sink: &Sink<L>, slot: L::Slot) -> Option<Copiable<L>> {
    (sink.copies.iter())
        .find(|copy| copy.copier == slot && !copy.original_face.is_face_down())
        .map(|copy| copy.values)
}

/// The copiable values the object in `slot` enters with as `entry` says: those of the
/// permanent it chose to copy (`copied`, [`copy_to_enter`]), or else its own with the face
/// `entry` turns up.
pub(crate) fn entering_values<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
) -> Copiable<L> {
    copied.unwrap_or_else(|| s.copiable(slot).turned(t, entry.face))
}

/// What `find` reads of an entering replacement of the object in `slot`, entering as `entry`
/// says, as a copy of `copied` if it chose one, if its face has one: none when the object would not have that ability on the
/// battlefield ([`layers::lost_entering`], CR 614.12).
///
/// [`Full`] if finding what it would have ran out of room.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
fn kept_entering<L: Layout, T>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
    find: impl FnOnce(&crate::card::Face) -> Option<(AbilityIx, T)>,
) -> Result<Option<T>, Full> {
    let face = entering_values(s, t, slot, entry, copied).face(t);
    let Some((ability, found)) = find(face) else {
        return Ok(None);
    };
    let lost = layers::lost_entering(s, t, slot, entry, face, copied)?;
    Ok((!lost.contains(ability)).then_some(found))
}

/// The life an "unless you pay N life" replacement of the entering object asks for, if it has
/// one ([`Rewrite::EntersTappedUnlessPayLife`]), with the index of its ability.
fn life_asked(face: &crate::card::Face) -> Option<(AbilityIx, u8)> {
    (0u8..).zip(face.abilities).find_map(|(n, a)| {
        if let Rewrite::EntersTappedUnlessPayLife(life) = a.replacement()?.rewrite {
            Some((AbilityIx::new(n), life))
        } else {
            None
        }
    })
}

/// The life an entering replacement of the object in `slot` asks for as it enters as
/// `entry` says, if any ([`kept_entering`]). None when an effect would have it enter untapped
/// whatever its controller chose ("Lands you control enter untapped."), so nobody is asked to
/// pay for what they get anyway.
pub fn life_to_enter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
) -> Result<Option<u8>, Full> {
    let life = kept_entering(s, t, slot, entry, None, life_asked)?;
    if life.is_some() && told_to_enter_untapped(s, t, slot, entry)? {
        return Ok(None);
    }
    Ok(life)
}

/// Whether an effect of a permanent on the battlefield has the object in `slot` enter untapped
/// as `entry` says it enters ([`Rewrite::EntersUntapped`]). One AND while none is there.
pub(crate) fn told_to_enter_untapped<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
) -> Result<bool, Full> {
    let controller = entering_player(s, slot, entry.controller);
    Ok(others::enters_untapped(s, t, slot, entry, None, controller)?.is_some())
}

/// Records the value of `kind` the permanent in `slot` chooses as it enters under `player`'s
/// control ([`choose_value`]), if it chooses one.
fn choose<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    chosen: (ChosenKind, Option<&'static Filter>),
) -> Result<(), Full> {
    if let Some(value) = choose_value(s, t, sink, slot, player, chosen)? {
        sink.chosen.push((slot, value))?;
    }
    Ok(())
}

/// The value of `kind` that the permanent in `slot` chooses as it enters under `player`'s
/// control ([`Rewrite::Choose`]), among the names of cards `among` accepts if it says, asked
/// through the record of answers ([`answer`]). A catalog longer than one decision holds is
/// asked a page at a time ([`catalog::entering_page`]), each page a question of its own. A
/// player is one pick among the players offered ([`choose::player`]), and none is chosen where
/// none can be.
fn choose_value<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    (kind, among): (ChosenKind, Option<&'static Filter>),
) -> Result<Option<ChosenValue<L>>, Full> {
    if matches!(kind, ChosenKind::Player | ChosenKind::Opponent) {
        return choose::player(s, sink, slot, player, kind);
    }
    if kind == ChosenKind::TwoPlayers {
        return choose::two_players(s, sink, slot, player);
    }
    if kind == ChosenKind::TwoColors {
        return choose::two_colors(s, t, sink, slot, player).map(Some);
    }
    if kind == ChosenKind::ColorAndCreatureType {
        // Two questions, the color first, whose answers are one value.
        let color = choose_value(s, t, sink, slot, player, (ChosenKind::Color, None))?;
        let of = (ChosenKind::CreatureType, None);
        let creature_type = choose_value(s, t, sink, slot, player, of)?;
        return Ok(match (color, creature_type) {
            (Some(ChosenValue::Color(color)), Some(chosen)) => {
                Some(ChosenValue::ColorAndCreatureType {
                    color,
                    creature_type: chosen.number(),
                })
            }
            _ => None,
        });
    }
    let mut start = 0;
    loop {
        let (d, more) = catalog::entering_page(t, player, (kind, among), slot, start)?;
        let chosen = d.candidates.option(answer(s, sink, &d)?);
        if more && chosen == Some(Opt::Number(L::Count::from(ANOTHER))) {
            start += catalog::PAGE;
            continue;
        }
        return Ok(Some(catalog::value(kind, chosen)));
    }
}

/// What the object in `slot` chooses as it enters as `entry` says, as a copy of `copied` if it
/// chose one, if it chooses ([`kept_entering`]): the kind of value, and the filter of the card names it offers.
pub(crate) fn chosen_to_enter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
) -> Result<Option<(ChosenKind, Option<&'static Filter>)>, Full> {
    kept_entering(s, t, slot, entry, copied, chooses)
}

/// The kind of value the face `face` chooses as it enters, if it chooses one
/// ([`Rewrite::Choose`]), and the filter of the names it offers, with the index of its ability.
#[allow(clippy::type_complexity, reason = "a pair of the rewrite's two fields")]
fn chooses(face: &crate::card::Face) -> Option<(AbilityIx, (ChosenKind, Option<&'static Filter>))> {
    (0u8..)
        .zip(face.abilities)
        .filter_map(|(n, a)| Some((n, a.replacement()?)))
        .filter(|(_, r)| r.replaces == Replaced::ThisEnters)
        .find_map(|(n, r)| {
            if let Rewrite::Choose(kind, among) = r.rewrite {
                Some((AbilityIx::new(n), (kind, among)))
            } else {
                None
            }
        })
}

/// The loyalty the permanent entering with `face` starts with, `x` being the X of the spell it
/// was (see CR 107.3m), or 0 if no spell became it. A printed loyalty of X is that X, unless a
/// copy exception sets another number.
fn starting_loyalty<L: Layout>(
    t: &GameTable,
    values: Copiable<L>,
    face: &crate::card::Face,
    x: L::Count,
) -> L::Count {
    if !face.loyalty_x {
        return values.starting_loyalty(t, face.loyalty.unwrap_or(0), x);
    }
    // An exception answers the same whatever the printed number is.
    let (none, one) = (
        values.starting_loyalty(t, 0, x),
        values.starting_loyalty(t, 1, x),
    );
    if none == one { none } else { x }
}
