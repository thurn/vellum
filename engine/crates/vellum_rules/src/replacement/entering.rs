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

mod amounts;
pub(super) mod as_enters;
mod asked;
mod attacking;
pub(super) mod choose;
mod condition;
mod control;
mod controlled;
pub(super) mod copied_counters;
mod copying;
mod exiled_pair;
mod modified;
mod named_copies;
pub(super) mod others;
use amounts::{counters_if, exiled_to_pay, starting_loyalty};
use asked::kept_entering;
pub use asked::life_to_enter;
pub(crate) use asked::{chosen_to_enter, told_to_enter_untapped};
pub(crate) use attacking::tokens_choose_whom;
use choose::choose;
pub(super) use choose::remember_permanents;
pub(crate) use choose::{choose_value, player as choose_player};
pub(super) use control::entering_as;
pub(crate) use control::takers_may_ask;
pub(crate) use controlled::{controls_at_least, few_other_lands};
pub(crate) use copying::{copy_question, shown_with_face, values_copied};
pub(crate) use modified::modified_as_entered;
pub(crate) use named_copies::{
    enters_as_named_copy, foreseen as foreseen_named_copy, tokens_enter_as_named_copy,
};
pub(crate) use others::{enters_with_additional, gained_types};

use vellum_card::{Amount, CastingKind, ChosenKind, Condition, Objects, PaidAmount, Types};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::effects::enters_with::EntryCounters;
use vellum_kernel::event::EnteringCopy;
use vellum_kernel::query::Copiable;

use super::entry_choice::chosen_counters;
use super::{Move, Source, replacements};

use crate::card::{Ability, AbilityIx, AbilityKind, ObjectAbility, Replaced, Replacement, Rewrite};
use crate::continuous::layers;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Entry, Preparation, ReplacementKind, Sink};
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
pub(super) fn entering<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (slot, batch): (L::Slot, &[L::Slot]),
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
    let copied = layers::as_it_enters(s, t, slot, entry, copied)?;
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
        // One that enters attached to a creature becomes attached to it as it enters.
        if replacement.replaces != Replaced::ThisEnters
            && !chooses_as_it_attaches(s, t, replacement, &entry, controller)
        {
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
        // Kicked, which is about the kicker that the ability is linked to: a spell that enters as a
        // copy of another card paid a kicker of its own card and none of the copied one's (see
        // CR 607.2a and see CR 702.33e).
        if let Some(Condition::Paid(CastingKind::Kicker | CastingKind::SecondKicker)) =
            ability.condition()
            && copied.is_some_and(|copied| copied.record(t).0 != s.definition(slot).record(t).0)
        {
            continue;
        }
        // What it enters with beside its counters, which are counted below as if they were alone.
        let rewrite = if let Rewrite::EntersWithCountersAnd(kind, n, keywords) = replacement.rewrite
        {
            entry.otherwise = entry.otherwise.union(keywords);
            Rewrite::EntersWithCounters(kind, n)
        } else if let Rewrite::EntersWithCountersAndAbility(kind, n, _) = replacement.rewrite {
            entry.is_modified_by(replacement)?;
            Rewrite::EntersWithCounters(kind, n)
        } else {
            replacement.rewrite
        };
        match rewrite {
            Rewrite::EntersTapped => entry.tapped = true,
            Rewrite::NoteLifeTotal => entry.noted_life = Some(s.player(controller).life()),
            Rewrite::PayLifeAsEnters => {
                let paid = super::paid_entry::pay_any_life(s, t, sink, slot, controller, None)?;
                entry.life_paid = Some(paid);
            }
            Rewrite::PayLifeAsEntersUpTo(most) => {
                let paid =
                    super::paid_entry::pay_any_life(s, t, sink, slot, controller, Some(*most))?;
                entry.life_paid = Some(paid);
            }
            // CR 614.1c: "Effects that read ... 'As [this permanent] enters . . . ' ... are
            // replacement effects."
            Rewrite::LoseLifeAsEnters(amount) => {
                super::paid_entry::lose_as_enters(s, t, sink, slot, controller, *amount)?;
            }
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
            // "As this creature enters, roll X d6. It enters with a number of +1/+1 counters on it
            // equal to the total of those results." X is as above.
            Rewrite::EnterWithRolledCounters(roll) => {
                let n = as_enters::rolled(s, t, sink, slot, controller, (roll, entry.x))?;
                entry.enters_with(CounterKind::PlusOne, n)?;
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
            // "The number of cards you removed from the draft", "the highest number you noted":
            // what the setup noted for the player who controls it, none with no draft.
            Rewrite::EntersWithCounters(kind, &Amount::RemovedFromDraft(card)) => {
                let n = t.draft_notes(controller, card).removed;
                entry.enters_with(kind, others::count::<L>(n.into())?)?;
            }
            Rewrite::EntersWithCounters(kind, &Amount::HighestNotedInDraft(card)) => {
                let n = t.draft_notes(controller, card).highest;
                entry.enters_with(kind, others::count::<L>(n.into())?)?;
            }
            // Like sunburst, count the colors spent on the entering spell (see CR 702.44a:
            // "for each color of mana spent to cast it"). The ability specifies the counter kind.
            Rewrite::EntersWithCounters(kind, Amount::Paid(PaidAmount::ColorsSpent)) => {
                entry.enters_with(kind, others::cast_colors(s, slot).into())?;
            }
            // "Two +1/+1 counters on it for each time it was kicked": what the spell still in
            // this slot remembers of its kicker payments (see CR 702.33d).
            Rewrite::EntersWithCounters(
                kind,
                &amount @ (Amount::Paid(PaidAmount::TimesKicked) | Amount::Times(_, Amount::Paid(PaidAmount::TimesKicked))),
            ) => {
                let kicks = crate::casting::entering_kicks(s, slot, entry.paid);
                entry.enters_with(kind, as_enters::multiple::<L>(amount, kicks)?)?;
            }
            // "For each creature sacrificed this way", "the total mana value of all cards revealed this
            // way": what the spell still in this slot remembers ([`State::number_for_spell`]).
            Rewrite::EntersWithCounters(
                kind,
                &amount @ (Amount::Paid(PaidAmount::SacrificedForSpell) | Amount::NotedOnSpell(_) | Amount::Times(_, Amount::Paid(PaidAmount::SacrificedForSpell))),
            ) => {
                entry.enters_with(kind, as_enters::multiple::<L>(amount, s.number_for_spell(slot))?)?;
            }
            // "The mana value of the returned creature", "the discarded card's mana value".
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
                | Amount::PlayersWithAtLeastMore(..)
                | Amount::PlayersWho(..)
                | Amount::CommanderCasts(..)
                | Amount::Greatest(..)
                | Amount::Least(..)
                // Count the battlefield before this permanent enters, including when
                // comparing players' counts. A product can also count pairs of mana spent.
                | Amount::Most(..)
                | Amount::Times(..)
                | Amount::Plus(..)
                | Amount::Sum(..)
                | Amount::Quotient(..)
                // "Each other spell cast this turn": one less if this permanent's was cast.
                | Amount::If { .. }
                | Amount::DividedBy { .. }
                | Amount::Distinct(..)
                // A life total below zero counts as none (see CR 107.1b).
                | Amount::Life(_)
                // "The total mana value of instant and sorcery cards in your graveyard".
                | Amount::ManaValue(Objects::InZoneOf {
                    zone: vellum_card::Zone::Graveyard,
                    ..
                })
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
                | Amount::Counters(Objects::All { .. } | Objects::Other(Objects::All { .. }), _)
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
            Rewrite::EntersWithCounters(kind, Amount::Paid(PaidAmount::ManaSpent(Objects::This))) => {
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
                if let Some((kind, n)) = others::sunburst(s, slot, face, &entry) {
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
            Rewrite::Choose(ChosenKind::WordOfEach, _) => {
                choose::word_of_each(s, t, sink, slot, face)?;
            }
            Rewrite::Choose(kind, among) => {
                choose(s, t, sink, slot, controller, (kind, among))?;
            }
            Rewrite::ChooseKeywords { among, count } => {
                choose::keywords(s, sink, slot, controller, (among, count))?;
            }
            Rewrite::ChooseSharedCardType(cards) => {
                choose::shared_card_type(s, t, sink, slot, controller, cards)?;
            }
            Rewrite::ChooseByOpponent(kind) => {
                choose::by_opponent(s, t, sink, slot, controller, kind)?;
            }
            Rewrite::ChooseOpponentSecretly => {
                choose::opponent_secretly(s, sink, slot, controller)?;
            }
            Rewrite::ChooseNamesWithOpponent { .. } => {
                if let Rewrite::ChooseNamesWithOpponent { ref among } = replacement.rewrite {
                    choose::names_with_opponent(s, t, sink, slot, controller, among)?;
                }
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
            Rewrite::ExchangeRulesTextWithChosen(among) => {
                choose::permanent(s, t, sink, slot, controller, (among, true))?;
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
                as_enters::also(s, t, sink, (slot, batch), controller, (ability, kicks))?;
            }
            // `EntersUnderChosenOpponent`, `EntersAsForm` and `EntersAsFlippedForm` are applied before these ([`copying::entering_copy`]), after `EnterAsCopy`.
            // `EnterAsCopy` is applied first ([`copy_to_enter`]), a copied one of another
            // ability among them (see CR 616.1f). `EntersUnless`
            // and `Devour` are applied last, by whatever moves the permanent, which can pay
            // its cost or sacrifice what it devours ([`super::paying_to_enter`]). The card table holds no other rewrite of entering.
            Rewrite::EnterAsCopy { .. }
            | Rewrite::EnterAsCopyWithCounter { .. }
            | Rewrite::EnterAsCopyGaining { .. }
            | Rewrite::EnterAsCopyThenGain { .. }
            | Rewrite::EnterAsCopyWithCounters { .. }
            | Rewrite::CopyOneExilePair { .. }
            | Rewrite::EnterAsCopyWithCopiedCounters { .. }
            | Rewrite::EntersAsFlippedForm(_)
            | Rewrite::MayAttachTo(_)
            | Rewrite::EntersAsForm(_)
            | Rewrite::EntersUnless { .. }
            | Rewrite::SacrificeAllFirst(_)
            | Rewrite::ThenSacrifice(_)
            | Rewrite::ForEach { .. }
            | Rewrite::EnterWithRolledBasePt { .. }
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
            | Rewrite::ExtraSpellCopy
            | Rewrite::ExtraDieIgnoreLowest
            | Rewrite::ExtraDieChooseIgnored
            | Rewrite::AdjustDie { .. }
            | Rewrite::PaidRerollOnce(_)
            | Rewrite::ExchangeDieWithBasePt { .. }
            | Rewrite::ExtraPlanarDie
            | Rewrite::AttachToChosenPlayer
            | Rewrite::BecomeCopyOf { .. }
            | Rewrite::ChooseCard(_)
            | Rewrite::ScryFirst(_)
            | Rewrite::ExploreTwice
            | Rewrite::DrawFirst(_)
            | Rewrite::None
            | Rewrite::ToZone(_)
            | Rewrite::ToZoneWithCounter(..)
            | Rewrite::ToZoneWithCounters(..)
            | Rewrite::ExileLinked
            | Rewrite::ExileThenTrigger(_)
            | Rewrite::ExileUntilNextEndStep(_)
            | Rewrite::Instead
            | Rewrite::MaySkipStepForLife(_)
            | Rewrite::ToHandRevealedUnplayable
            | Rewrite::MayInstead
            | Rewrite::ToLibraryBottom
            | Rewrite::MayToLibraryTop
            | Rewrite::Dredge(_)
            | Rewrite::ReturnToBattlefield
            | Rewrite::MaySkipTurnToUntap
            | Rewrite::SkipExtraTurn
            | Rewrite::SplitOpponentDraw
            | Rewrite::DrawFromBottom
            | Rewrite::ExileAndTakeTurn
            | Rewrite::RemoveCounterToUntap(_)
            | Rewrite::RemoveAllCountersInsteadOfUntapping(_)
            | Rewrite::Multiply(_)
            | Rewrite::Madness
            | Rewrite::RevealAndPutOnBottom
            | Rewrite::RevealAndShuffleIntoLibrary
            | Rewrite::ShuffleIntoLibrary
            | Rewrite::DealtTo(_)
            | Rewrite::DealtToItsController
            | Rewrite::RedirectNext { .. }
            | Rewrite::RedirectNextEvent { .. }
            | Rewrite::RedirectAllFrom { .. }
            | Rewrite::RedirectNextToController { .. }
            | Rewrite::RedirectAllToController
            | Rewrite::DealtToPlayer(_)
            | Rewrite::AlsoDealtToController
            | Rewrite::RemoveCountersInstead(_)
            | Rewrite::MayBeDealtToYou
            | Rewrite::SetDamage(_)
            | Rewrite::MultiplyNext { .. }
            | Rewrite::PreventAll
            | Rewrite::PreventAndAddCounters(_)
            | Rewrite::PreventAndPutCounter(_)
            | Rewrite::PreventAndRemoveOneCounter(_)
            | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
            | Rewrite::InsteadDamagedPlayerMills
            | Rewrite::InsteadDamagedPlayerExiles
            | Rewrite::CountersOnThisAndDamagedPlayerMills(_)
            | Rewrite::DestroyInsteadOnce
            | Rewrite::InsteadSacrificePermanents
            | Rewrite::DealAndClearPriorDamage
            | Rewrite::PreventAndRemoveCounters(..)
            | Rewrite::PreventAndRemoveUpTo(_)
| Rewrite::PreventOnePerCounterRemoved(_)
            | Rewrite::PreventRemoveAndCreateTokens(..)
            | Rewrite::PreventRemoveAndDistribute { .. }
            | Rewrite::PreventAndTrigger(_)
            | Rewrite::PreventAndMill(_)
            | Rewrite::MayCreateInstead(_)
            | Rewrite::CreateInstead(_)
            | Rewrite::PreventAndMillTimes { .. }
            | Rewrite::PreventAndBothDrawHalf
            | Rewrite::PreventAndSourceControllerDraws
            | Rewrite::PreventAndGiveToOpponent
            | Rewrite::Regenerate
            | Rewrite::PreventHalfRoundedUp
            | Rewrite::PreventAndExileTop
            | Rewrite::ExileGraveyardOrLose
            | Rewrite::PreventAndExileFromGraveyard
            | Rewrite::PreventAndGainLife
            | Rewrite::PreventAndAddCountersToDamaged(_)
            | Rewrite::PreventAndCreateTokens(_)
            | Rewrite::PreventAndShuffleIntoLibrary
            | Rewrite::ExileAndMayPlayFree
            | Rewrite::LeaveOneLoyalty
            | Rewrite::Prevent(_)
            | Rewrite::PreventCounted(_)
            | Rewrite::PreventCountedPerSource(_)
            | Rewrite::MayPreventCounted(_)
            | Rewrite::PreventAllBut(_)
            | Rewrite::PreventAllIfAtMost(_)
            | Rewrite::AtMost(_)
            | Rewrite::DealtToSourceController
            | Rewrite::PreventAllIfSharesColor
            | Rewrite::CreateUnder(_)
            | Rewrite::HalveRoundedDown
            | Rewrite::EnterAsCopyOf(_)
            | Rewrite::DamageLifeFloor(_)
            | Rewrite::Minus(_)
            | Rewrite::AsCounters(_)
            | Rewrite::AsCountersOnThis(_)
            | Rewrite::SearchTop(_)
            | Rewrite::MayRevealToLibraryTop
            | Rewrite::EffectDiscardToTop
            | Rewrite::PlusAmount(_)
            | Rewrite::AtLeast(_)
            | Rewrite::Plus(_)
            | Rewrite::ExileSourceAndSetLife(_)
            | Rewrite::TransformAndSetLifeOrLose(_)
            | Rewrite::DrawInstead
            | Rewrite::LoseThatMuchLife
            | Rewrite::GainNoLife
            | Rewrite::GainThatMuchLife
            | Rewrite::OneThenChangeRule
            // Read as the counters alone, above.
            | Rewrite::EntersWithCountersAnd(..)
            | Rewrite::EntersWithCountersAndAbility(..)
            // Chosen after its cost to enter is paid ([`super::with_chosen_counters`]).
            | Rewrite::EntersWithChosenCounters { .. }
            // What other permanents enter with: [`others`] reads it.
            | Rewrite::EntersTappedAndAttacking
            | Rewrite::EntersWithCountersAs(..)
            | Rewrite::WithEachCounterKindOn(_)
            | Rewrite::EnterModified(_)
            | Rewrite::FirstTokensAsChosenCopies(_)
            | Rewrite::MayCreateCopiesOf(_)
            | Rewrite::OrderPlanarTopTwo => continue,
        }
        crate::coverage::hit(ability);
    }
    // See CR 306.5b: "A planeswalker has the intrinsic ability". A copy whose exception took that
    // card type away has none of these counters.
    if (face.loyalty.is_some() || face.loyalty_x) && values.types(t).intersects(Types::PLANESWALKER)
    {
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
    if values.is_excepted() && !face_down {
        others::given_by_exceptions(s, t, slot, &mut entry, copied)?;
    }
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
    if t.can(Capability::GrantsEntryCounters) {
        others::given_by_grants(s, t, slot, &mut entry, copied)?;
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

/// Whether `replacement` has the permanent `entry` puts onto the battlefield, under the control of
/// `controller`, choose a value as it becomes attached to what it enters attached to.
fn chooses_as_it_attaches<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    replacement: &Replacement,
    entry: &Entry<L>,
    controller: Seat,
) -> bool {
    if let (Replaced::ThisAttaches(to), Rewrite::Choose(..)) =
        (replacement.replaces, replacement.rewrite)
        && let Some(vellum_kernel::Attachment::Object(host)) = entry.attach
    {
        s.object(host).on_battlefield()
            && to.matches(s, t, host, controller, &vellum_card::Words::NONE)
    } else {
        false
    }
}
