//! The static abilities that modify damage ([`Replaced::Damage`], [`Replaced::DamageTo`]), and
//! the affected player's choice of which modifier of the damage applies next.
//!
//! Implements: none. Gathers the damage modifiers that its parent module applies.

use super::{
    Candidate, Change, Damage, Key, Prevented, affected, chosen_pair, colorless, limits, per_source,
};
use crate::card::{Ability, AbilityKind, Replaced, Replacement, Rewrite};
use crate::continuous::rule_change;
use crate::departed::departed_matches_x;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{Recipient, ReplacementKind};
use crate::state::{ObjectRef, RuleKind, State};
use crate::table::GameTable;

use vellum_card::{ChosenKind, DamageMatch, Filter, Governed, Objects, Players, Recipients, Words};
use vellum_kernel::{Number as _, UnsignedNumber as _};

mod another;
mod followed;
mod milled;
mod order;
mod redirected;
mod whole;
pub(crate) use redirected::redirects;
pub(super) use redirected::{redirect, redirected, redirected_to};

/// The active player has every prohibition because each applies to everyone (see CR 615.12).
/// For a source filter, "you" is the current controller of each permanent making
/// the rule (see CR 109.5), even if two players have the same ability.
pub(super) fn unpreventable<L: Layout>(s: &State<L>, t: &GameTable, p: &Damage<L>) -> bool {
    let kind = RuleKind::CantPreventDamage;
    let of_kind = t.rules_of(kind);
    !of_kind.is_empty()
        && s.rules_for(s.turn().active())
            .common(of_kind)
            .iter()
            .any(|id| {
                let what = t.rule(id).what;
                if let Governed::PreventDamage { combat_only } = what {
                    return !combat_only || p.combat;
                }
                let Governed::PreventDamageBy {
                    combat_only,
                    source,
                } = what
                else {
                    unreachable!("a rule that prohibits damage prevention")
                };
                (!combat_only || p.combat)
                    && rule_change::makers(s, t, kind).any(|(slot, made, you)| {
                        // "Damage that would be dealt by this creature can't be prevented": the
                        // permanent with the ability is the source, which a filter read without
                        // a resolution cannot say.
                        made == id
                            && if source == Filter::OneOf(&Objects::This) {
                                p.source.slot == slot && s.is_current(p.source)
                            } else {
                                accepts_source(s, t, source, p.source, you, &s.words_of(slot))
                            }
                    })
            })
}

/// Adds the static abilities that change how much damage `p` deals: "it deals double that damage
/// instead" ([`Rewrite::Multiply`]) and "it deals that much damage plus N instead"
/// ([`Rewrite::Plus`]) or "minus N instead" ([`Rewrite::Minus`]), raise it to an amount it is below
/// ([`Rewrite::AtLeast`]), lower it to one it is above ([`Rewrite::AtMost`]), put counters instead
/// of it ([`Rewrite::AsCounters`]), or prevent it
/// ("prevent all combat damage that would be dealt to this", [`Rewrite::PreventAll`], or N of it,
/// [`Rewrite::Prevent`], or an amount counted now of it, [`Rewrite::PreventCounted`], or of all
/// that its source deals at one time, [`Rewrite::PreventCountedPerSource`], or all but N of what
/// each source among its tokens deals, [`Rewrite::PreventAllBut`], where that is less) if it is
/// `preventable`, or prevent it and put one counter on its permanent
/// ([`Rewrite::PreventAndPutCounter`]), have players mill cards ([`Rewrite::PreventAndMill`],
/// [`Rewrite::InsteadDamagedPlayerMills`]) or two players draw them
/// ([`Rewrite::PreventAndBothDrawHalf`]), each where its [`DamageMatch`] accepts the source, the
/// recipient and whether it is combat damage (see CR 614.1a). Out of line: only a game with such a
/// card or one that prevents damage to players comes here.
#[cold]
#[inline(never)]
pub(super) fn changed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: &Damage<L>,
    (preventable, counters): (bool, &Prevented<L>),
    add: &mut impl FnMut(Candidate<L::Slot>) -> Result<(), Full>,
) -> Result<(), Full> {
    let changes = |_, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite:
                change @ (Rewrite::Multiply(_)
                | Rewrite::Plus(_)
                | Rewrite::PlusAmount(_)
                | Rewrite::Minus(_)
                | Rewrite::AtLeast(_)
                | Rewrite::AtMost(_)
                | Rewrite::PreventAllIfAtMost(_)
                | Rewrite::PreventAllIfSharesColor
                | Rewrite::AsCounters(_)
                | Rewrite::AsCountersOnThis(_)
                | Rewrite::PreventAll
                | Rewrite::PreventAndPutCounter(_)
                | Rewrite::Prevent(_)
                | Rewrite::PreventCounted(_)
                | Rewrite::PreventCountedPerSource(_)
                | Rewrite::MayPreventCounted(_)
                | Rewrite::PreventAllBut(_)
                | Rewrite::PreventAndMill(_)
                | Rewrite::PreventAndMillTimes { .. }
                | Rewrite::InsteadDamagedPlayerMills
                | Rewrite::InsteadDamagedPlayerExiles
                | Rewrite::CountersOnThisAndDamagedPlayerMills(_)
                | Rewrite::PreventAndBothDrawHalf
                | Rewrite::PreventHalfRoundedUp
                | Rewrite::HalveRoundedDown
                | Rewrite::PreventAndExileTop
                | Rewrite::ExileGraveyardOrLose
                | Rewrite::PreventAndExileFromGraveyard
                | Rewrite::PreventAndGainLife
                | Rewrite::PreventAndAddCountersToDamaged(_)
                | Rewrite::PreventAndCreateTokens(_)
                | Rewrite::PreventAndShuffleIntoLibrary),
        } if a.kind() == AbilityKind::Replacement && (preventable || !only_prevents(change)) => {
            Some((matching, change))
        }
        _ => None,
    };
    for (slot, ability, a, (matching, rewrite)) in
        super::super::replacements(s, t, ReplacementKind::Damage, changes)
    {
        if accepts(s, t, matching, slot, p) {
            // See CR 614.1a: "Effects that use the word 'instead' are replacement effects."
            let change = if let Rewrite::Multiply(n) = rewrite {
                Change::Multiply(n)
            } else if let Rewrite::Plus(n) = rewrite {
                Change::Plus(u32::from(n))
            } else if let Rewrite::PlusAmount(amount)
            | Rewrite::PreventCounted(amount)
            | Rewrite::PreventCountedPerSource(amount)
            | Rewrite::MayPreventCounted(amount) = rewrite
            {
                let by = (slot, ability);
                match per_source::counted(s, t, (p, counters), by, (rewrite, *amount))? {
                    Some(change) => change,
                    None => continue,
                }
            } else if let Rewrite::AtLeast(amount) = rewrite {
                // "Would deal an amount of damage less than" it: other damage is untouched.
                let n = crate::interpret::amount_for(s, t, slot, s.controller(slot), *amount)?;
                if p.amount.to_i64() >= i64::from(n) {
                    continue;
                }
                Change::AtLeast(n)
            } else if let Some(change) = whole::change(rewrite) {
                change
            } else if limits::says(rewrite) {
                match limits::change(s, t, (p, counters), rewrite) {
                    Some(change) => change,
                    None => continue,
                }
            } else if let Some(change) = whole::beside_prevention(rewrite, preventable) {
                change
            } else if let Rewrite::Prevent(n) = rewrite {
                Change::PreventEach(n.into())
            } else if let Rewrite::PreventAllBut(n) = rewrite {
                // Damage no greater than that waits for an effect that makes it more.
                if p.amount.to_u64() <= u64::from(n).saturating_mul(counters.sources()) {
                    continue;
                }
                Change::PreventAllBut(n)
            } else if let Some(change) = milled::change(s, slot, p, preventable, rewrite) {
                change
            } else if let Some(change) = followed::change(rewrite) {
                change
            } else {
                unreachable!("only damage modifiers were selected")
            };
            crate::coverage::hit(a);
            add(Candidate {
                key: Key::Ability(slot, ability),
                change,
                at: 0,
                shown: Some(slot),
            })?;
        }
    }
    Ok(())
}

/// Whether `change` does nothing to damage that can't be prevented: neither the prevention nor
/// something else in place of it happens.
fn only_prevents(change: Rewrite) -> bool {
    followed::change(change).is_some()
        || matches!(
            change,
            Rewrite::PreventAll
                | Rewrite::Prevent(_)
                | Rewrite::PreventCounted(_)
                | Rewrite::PreventCountedPerSource(_)
                | Rewrite::MayPreventCounted(_)
                | Rewrite::PreventAllBut(_)
                | Rewrite::PreventAllIfAtMost(_)
                | Rewrite::PreventAllIfSharesColor
                | Rewrite::PreventHalfRoundedUp
                | Rewrite::PreventAndExileFromGraveyard
        )
}

/// Whether the damage replacement of the permanent in `slot` applies to `p`: its filter of the
/// source, its recipients and its kind of damage, all read for that permanent's controller. A
/// source that has left the zone it dealt damage from (a creature sacrificed to pay for its
/// own ability) is read as it last existed where a row says how ([`departed`], see
/// CR 608.2h), and otherwise where it is now, where its colors and owner are those it had.
pub(super) fn accepts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    matching: &DamageMatch,
    slot: L::Slot,
    p: &Damage<L>,
) -> bool {
    if matching.combat.is_some_and(|combat| combat != p.combat) {
        return false;
    }
    if matching.source == DamageMatch::BETWEEN_CHOSEN_PLAYERS.source {
        return chosen_pair::accepts(s, slot, p);
    }
    let (you, words) = (s.controller(slot), s.words_of(slot));
    if matching.source == Filter::OneOf(&Objects::This) {
        // "Damage that would be dealt by this creature": the permanent with the ability is the
        // source, which a filter read without a resolution cannot say.
        if p.source.slot != slot || !s.is_current(p.source) {
            return false;
        }
    } else if matching.source == Filter::OneOf(&Objects::AttachedTo) {
        // "Dealt by enchanted creature": the permanent this one is attached to.
        if s.object(slot).attached_to() != Some(p.source.slot) || !s.is_current(p.source) {
            return false;
        }
    } else if let Filter::All(parts) = matching.source
        && another::is_said_by(parts)
    {
        if !another::leaves_in(s, slot, parts, p.source)
            || !(parts.iter().filter(|&&part| !another::says(part))).all(|&part| {
                accepts_source_x(s, t, part, p.source, you, &words, it(s, t, matching, slot))
            })
        {
            return false;
        }
    } else if matching.source == Filter::Chosen(ChosenKind::CardName) {
        // "Sources with the chosen name": the name the permanent with the ability chose as it
        // entered (see CR 607.2d), which no filter read without a resolution knows. A source
        // that has left is read as it last existed (see CR 608.2h).
        if !(s.card_names_chosen(t, slot)).any(|name| source_has_name(s, t, p.source, name)) {
            return false;
        }
    } else if matching.source != Filter::Any
        && !accepts_source_x(
            s,
            t,
            matching.source,
            p.source,
            you,
            &words,
            it(s, t, matching, slot),
        )
    {
        return false;
    }
    let Some(to) = matching.to else {
        return true;
    };
    // "A permanent the chosen player controls": the filter reads the choice of the permanent with
    // the ability as X (see CR 607.2d).
    let passes = |filter: Filter, r: L::Slot| {
        filter.matches_x(s, t, r, you, &words, s.chosen_x(t, slot, &filter))
    };
    let permanents = |objects: Objects, r: L::Slot| {
        // "Other permanents you control": all but the permanent with the ability.
        if let Objects::Other(&Objects::All { filter, .. }) = objects {
            r != slot && passes(filter, r)
        } else if let Objects::All { filter, .. } = objects {
            // A filter isn't told whose band it asks about.
            if filter == Filter::BandedWithThis {
                return s.is_banded_with(r, slot);
            }
            passes(filter, r)
        } else {
            // "Dealt to enchanted creature": the permanent this one is attached to.
            (objects == Objects::This && r == slot)
                || (objects == Objects::AttachedTo && s.object(slot).attached_to() == Some(r))
        }
    };
    match (to, p.to) {
        (
            Recipients::Players(players) | Recipients::Both(players, _),
            Recipient::Player(player),
        ) => {
            // See CR 303.4b: "The object or player an Aura is attached to is called enchanted."
            if players == Players::Enchanted {
                s.object(slot).enchanted_player() == Some(player)
            } else if players == Players::Chosen {
                // See CR 607.2d: a "chosen player" is the one the linked ability of the same
                // permanent chose.
                s.chosen_player(slot) == Some(player)
            } else {
                s.is_for(&players, player, you)
            }
        }
        (
            Recipients::Permanents(objects) | Recipients::Both(_, objects),
            Recipient::Permanent(r),
        ) => s.is_current(r) && permanents(objects, r.slot),
        _ => false,
    }
}

/// Whether the source of damage `source` has `name`: as it last existed where it has left and a
/// row says how, and otherwise where it is now.
fn source_has_name<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    name: &str,
) -> bool {
    match (!s.is_current(source))
        .then(|| s.last_known(source))
        .flatten()
    {
        Some(known) => known.names(t).include(name),
        None => s.has_name(t, source.slot, name),
    }
}

/// What the source filter of `matching`, an ability of the permanent in `slot`, reads as X: that
/// permanent for "creatures blocking it" ([`Filter::InCombatWith`]) and for "spells that target it"
/// ([`Filter::Targets`], see CR 115.9b), and otherwise what the permanent chose as it entered for
/// "sources of the chosen color" (see CR 607.2d), or nothing for a filter that reads none of them.
///
/// See [CR 115.9b]: "An object that looks for a '[spell or ability] that targets [something]'
/// checks the current state of that spell or ability's targets."
///
/// [CR 115.9b]: https://yawgatog.com/resources/magic-rules/#R1159b
#[inline]
fn it<L: Layout>(s: &State<L>, t: &GameTable, matching: &DamageMatch, slot: L::Slot) -> u32 {
    if matching.source.reads_spell_targets() {
        crate::filter::source_as_x(slot)
    } else if matching.source.reads_block() {
        crate::filter::object_as_x(s.object_ref(slot))
    } else {
        s.chosen_x(t, slot, &matching.source)
    }
}

/// [`accepts_source_x`] with an X of 0, for a filter that reads none.
#[inline]
pub(crate) fn accepts_source<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    filter: Filter,
    source: ObjectRef<L>,
    you: Seat,
    words: &Words,
) -> bool {
    accepts_source_x(s, t, filter, source, you, words, 0)
}

/// Whether `filter`, read for `you`, accepts `source` as a source of damage: [`accepts_object`], but
/// with no color where a static ability makes it a colorless source ([`colorless::is_colorless`]).
pub(super) fn accepts_source_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    filter: Filter,
    source: ObjectRef<L>,
    you: Seat,
    words: &Words,
    x: u32,
) -> bool {
    if colorless::is_colorless(s, t, source) {
        return colorless::accepts(s, t, filter, source, you, words, x);
    }
    accepts_object(s, t, filter, source, you, words, x)
}

/// Whether `filter`, read for `you`, accepts the object `source`: as it last existed
/// where it has left and a row says how ([`departed_matches_x`]), and otherwise where it is now.
/// `x` is what the filter reads as X: the permanent with the ability, for one that asks what is
/// in a block with it.
pub(crate) fn accepts_object<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    filter: Filter,
    source: ObjectRef<L>,
    you: Seat,
    words: &Words,
    x: u32,
) -> bool {
    // One that has phased out is treated as though it did not exist (see CR 702.26b).
    let gone = !s.is_current(source) || s.object(source.slot).is_phased_out();
    let row = gone.then(|| s.last_known(source)).flatten();
    match row {
        Some(row) => departed_matches_x(s, t, filter, (source.slot, row), you, words, x),
        None => filter.matches_x(s, t, source.slot, you, words, x),
    }
}

/// Adds the static abilities that prevent all damage that would be dealt to `player`
/// ([`Replaced::DamageTo`]): "Prevent all damage that would be dealt to you." One that also puts
/// a counter on its permanent ([`Rewrite::PreventAndPutCounter`]) is added even if the damage is
/// not `preventable` (see CR 615.12). Its players are
/// read for the controller of the permanent with the ability. Out of line: only a game with
/// such a card or a damage modifier comes here.
#[cold]
#[inline(never)]
pub(super) fn prevented_to_player<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    preventable: bool,
    add: &mut impl FnMut(Candidate<L::Slot>) -> Result<(), Full>,
) -> Result<(), Full> {
    let prevents = |_, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::DamageTo(players),
            rewrite: Rewrite::PreventAndPutCounter(kind),
        } if a.kind() == AbilityKind::Replacement => {
            let prevents = preventable;
            Some((players, Change::PreventForCounter { kind, prevents }))
        }
        Replacement {
            replaces: Replaced::DamageTo(players),
            rewrite: Rewrite::PreventAll,
        } if a.kind() == AbilityKind::Replacement && preventable => {
            Some((players, Change::PreventAll))
        }
        _ => None,
    };
    for (slot, ability, a, (players, change)) in
        super::super::replacements(s, t, ReplacementKind::Damage, prevents)
    {
        if s.is_for(&players, player, s.controller(slot)) {
            crate::coverage::hit(a);
            add(Candidate {
                key: Key::Ability(slot, ability),
                change,
                at: 0,
                shown: Some(slot),
            })?;
        }
    }
    Ok(())
}

/// `c` with an object to show for it, where it has none yet and is a shield whose card is in a
/// public zone ([`super::shown`]) or a player's protection ([`super::protection_shown`]). A
/// shield that prevents all the damage and protection are shown by none until another effect is
/// worth choosing over them.
#[cold]
#[inline(never)]
fn shown_by_its_card<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: &Damage<L>,
    c: Candidate<L::Slot>,
) -> Result<Candidate<L::Slot>, Full> {
    if c.shown.is_some() {
        return Ok(c);
    }
    let shown = match c.key {
        Key::Shield(_) => {
            let mut shields = s.shields_for(super::subject(p.to), p.source, p.combat);
            match shields.find(|shield| shield.at == c.at) {
                Some(shield) => super::shown(s, t, shield.source)?,
                None => None,
            }
        }
        Key::Protection => super::protection_shown(s, t, p)?,
        Key::ShieldCounter | Key::Ability(..) | Key::Redirect(..) | Key::RedirectToPlayer(..) => {
            None
        }
    };
    Ok(Candidate { shown, ..c })
}

/// The effect of `found` to apply next, or none when none applies.
///
/// One that prevents all the damage is applied first, favoring effects that persist,
/// without asking: every order then ends with no damage dealt, and this one uses up the fewest
/// shields, which is what the affected player would choose. A shield counter that prevents
/// damage counts as using nothing up once it has removed a counter for damage dealt at the
/// same time, and otherwise comes after a shield that prevents the next damage, which ends
/// with the turn while the counter stays. When the damage could be redirected instead, the
/// permanent it goes to is dealt it if that is applied first, so the choice is offered, the
/// prevention by default.
///
/// An ability that prevents some of each damage ([`Change::PreventEach`]) and that amount is all
/// there is comes before a shield counter and a shield that prevents the next damage, and so uses
/// up neither. One its controller may decline ([`Change::MayPreventEach`]) is ordered the same
/// way, after those that ask nobody.
///
/// An ability that prevents all but some of the damage ([`Change::PreventAllBut`]) is a kind of its
/// own: before a shield of an amount it spares the shield, and after a multiplier or an addition it
/// leaves less. Two of them leave the lesser amount in either order.
///
/// An ability that halves the damage ([`Change::Half`]) is also a kind of its own, and so is an
/// effect that makes it one amount ([`Change::Exactly`]). Halving is offered after one that counts
/// the damage for the affected player, who would count all of it.
///
/// An effect that destroys the permanent instead of the next damage to it
/// ([`Change::DestroyInstead`]) is offered as one that puts counters instead, but against more damage
/// no order matters. A shield that gives something for what it prevents
/// ([`Change::PreventByShieldAndThen`]) is offered as an ability that does the same.
///
/// An effect that has each source deal no more than some amount ([`Change::AtMost`]) is a kind of its
/// own, offered after what makes the damage more. Beside an ability that prevents all but some, the
/// lesser amount is left in either order, so it waits for that. One that prevents what some tokens of
/// a stack deal, which is little enough ([`Change::PreventUpTo`]), is a kind of its own too.
///
/// What is left are shields of an amount, multipliers, additions, subtractions ([`Change::Less`]),
/// minimums ([`Change::AtLeast`]) and redirections. Effects of one of those kinds give the same
/// damage in any order, so shields are applied in the order they began, after an ability that
/// prevents some of each damage ([`Change::PreventEach`]), which leaves the shields more, and
/// multipliers, additions, subtractions and minimums in the order found. Effects of two kinds give
/// different damage in different orders (Furnace of Rath's ruling: "That player can either (a)
/// prevent 4 damage first and then let Furnace of Rath double the remaining 1 damage, taking 2
/// damage, or (b) double the damage to 10 and then prevent 4 damage, taking 6 damage."; Torbran,
/// Thane of Red Fell's: "If another effect modifies how much damage your red source would deal,
/// including preventing some of it, the player being dealt damage or the controller of the
/// permanent being dealt damage chooses an order in which to apply those effects."). So the
/// affected player chooses which applies next (see CR 616.1), offered the first of each kind: a
/// shield, a subtraction, a multiplier, an addition, a minimum, a redirection, the first offered by
/// default. A subtraction comes before a multiplier or an addition, as taking it first leaves no
/// more damage. 1 damage that one effect doubles and another raises to 4 is 4 if it is doubled
/// first and 8 if it is raised first. A shield whose card is in no public zone cannot be shown, and
/// is applied first without asking, as is protection that no permanent or public card gives.
///
/// An ability of the permanent that prevents the damage and puts that many counters on it
/// ([`Change::PreventForCounters`]), or triggers for that amount ([`Change::PreventForTrigger`]),
/// or one of another permanent that gives the affected player life or counters
/// ([`followed::wanted`]), is chosen over every effect that only prevents, which would leave it
/// less or nothing to count. Against a multiplier or an addition the order changes how many
/// counters it puts, or how much the trigger carries, so the player chooses, offered the ability
/// last. Two that do different things are both offered.
///
/// An ability that puts counters instead of the damage ([`Change::AsCounters`]) leaves no damage
/// for another to change. An effect that prevents all of the damage and is not used up by it is
/// applied before it, as it spares the counters. Beside every other kind the order changes how
/// many counters are put or what is left of a shield, so the player chooses: one who takes the
/// counters keeps a shield or a shield counter. Where the damage can't be prevented, the shield
/// counter would be removed for nothing, so the counters come first. Two such abilities are both of the source's
/// controller, and put the same counters whichever is first. Two that put them on their own
/// permanents ([`Change::AsCountersOnThis`]) are both offered.
///
/// An effect that removes counters instead of the damage ([`Change::RemoveCounters`]) is ordered as one
/// that puts counters on its own permanent.
///
/// An effect that has as much damage dealt to the source's controller too ([`Change::AlsoDealt`]) counts
/// what is there as it applies, so it is offered first, beside every other kind, also beside an effect
/// that prevents all of the damage.
///
/// An ability that prevents the damage and has players mill that many cards
/// ([`Change::PreventForMill`]) comes after an effect that prevents all of it, which spares the
/// affected player the cards. Against a shield of an amount, a multiplier or an addition the
/// order changes how many cards are milled or what is left of the shield, so the player chooses.
/// So does one that only has the damaged player mill instead, which is no prevention. Two such
/// abilities that have other players mill, or another number of cards, are both offered: the one
/// applied first leaves the other no damage. One that gives an opponent tokens for the damage
/// ([`Follows::Tokens`]) is offered as these are.
///
/// An ability that prevents the damage and has the permanent shuffled into a library
/// ([`Change::PreventForShuffle`]) comes after an effect that prevents all of it, which spares the
/// permanent. An effect that only changes how much damage there is doesn't matter to it, so it is
/// then applied without asking ([`whole::moves_in_any_order`]). Beside every other kind it is
/// offered.
///
/// An ability that prevents the damage and puts one counter on its permanent
/// ([`Change::PreventForCounter`]) also comes after an effect that prevents all of it, which spares
/// the counter. A multiplier, an addition or a minimum before it changes nothing, so it is applied
/// without asking unless a shield of an amount, a redirection, or another ability that counts the
/// damage it prevents applies too. Two such abilities are both offered, as the one applied first
/// leaves the other no damage. For damage that can't be prevented every order puts the counter,
/// unless the damage is redirected first.
///
/// An ability that prevents the damage and has that player and its controller draw cards
/// ([`Change::PreventForDraw`]), or its source's controller ([`Change::PreventForSourceDraw`]), is
/// offered beside an effect that prevents all of it, since the player may want the cards, or that
/// no one draws them, and beside every other kind. Against a shield counter or a protection of the
/// same permanent, the permanent stands for its ability and [`Opt::Done`] for the shield counter
/// or protection ([`order::ask`]). A shield that prevents all the damage is then shown by its card,
/// and a player's protection by what gives it ([`shown_by_its_card`]).
///
/// An ability of the permanent that prevents the damage and removes that many counters from it
/// ([`Change::PreventForRemoval`]) is offered after every other kind, an effect that prevents all
/// of the damage among them: that effect spares the counters, and the player may want what triggers
/// as they are removed. Against one of the permanent's own shield counters or protections, the
/// permanent stands for its ability and [`Opt::Done`] for the shield counter or protection. One
/// that prevents the damage and gives the permanent to an opponent ([`Change::PreventForControl`])
/// is offered the same way, as the player may want to keep the permanent or to lose it. It doesn't
/// count the damage, so an effect that only changes how much there is doesn't matter to it.
///
/// Two redirections send the damage to different permanents, and the one applied last decides
/// which is dealt it, so the first two are both offered. A third is offered next with whichever
/// of them was not chosen.
pub(super) fn choose<L: Layout>(
    game: &mut Game<'_, L>,
    p: &Damage<L>,
    found: &[Option<Candidate<L::Slot>>],
) -> Result<Option<Candidate<L::Slot>>, Full> {
    // See CR 616.1. Even two unlimited shields can produce different results when
    // one offers damage. Keep each such shield among the choices.
    if let Some(first) = found
        .iter()
        .flatten()
        .find(|c| c.change == Change::PreventLinked)
    {
        return order::linked(game, p, found, *first);
    }
    let others = super::prevented::others_on_this(found);
    let found = || found.iter().flatten().copied();
    let counter = Change::ShieldCounter { prevents: true };
    let player = affected(game.state(), p.to);
    let [for_counters, other_counters] = followed::wanted(&found(), player);
    let for_removal = found().find(|c| {
        matches!(
            c.change,
            Change::PreventForRemoval { .. } | Change::PreventForControl { .. }
        )
    });
    let [redirect, other_redirect] = super::redirect_next::redirections(found());
    let prevention = whole::prevention(&found(), p).filter(|_| for_counters.is_none());
    let for_draw = found().find(|c| c.change.has_cards_drawn());
    let puts_instead = |change| {
        matches!(
            change,
            Change::AsCounters { .. }
                | Change::AsCountersOnThis { .. }
                | Change::RemoveCounters { .. }
        )
    };
    let as_counters = found().find(|c| puts_instead(c.change));
    let also = found().find(|c| c.change == Change::AlsoDealt);
    let half = found().find(|c| matches!(c.change, Change::Half { .. }));
    let destroys = found().find(|c| c.change == Change::DestroyInstead);
    let takes_all = whole::instead(&found(), p, player);
    // Taking the counters, or halving, keeps a shield that the damage would use up.
    let used_up = prevention.is_some_and(|c| {
        c.change == Change::PreventNextTime || (c.change == counter && !p.shielded)
    });
    let rival = (also.or(for_draw).or(for_removal)).or(takes_all.filter(|_| used_up));
    if prevention.is_some() && redirect.is_none() && rival.is_none() {
        return Ok(prevention);
    }
    let prevention = match (prevention, p.to) {
        // A shield counter is shown by its permanent, which is not the one that puts counters.
        (Some(c), Recipient::Permanent(on)) if c.change == counter && takes_all.is_some() => {
            Some(Candidate {
                shown: Some(on.slot),
                ..c
            })
        }
        // A permanent's own shield counter or protection shares it with an ability of that
        // permanent that draws, removes counters, or gives it away; `order::ask` offers Opt::Done
        // for the counter or protection.
        (Some(c), Recipient::Permanent(on))
            if matches!(c.key, Key::ShieldCounter | Key::Protection)
                && for_draw
                    .into_iter()
                    .chain(for_removal)
                    .any(|r| r.shown == Some(on.slot)) =>
        {
            Some(Candidate {
                shown: Some(on.slot),
                ..c
            })
        }
        (Some(c), _) if rival.is_some() => {
            Some(shown_by_its_card(game.state(), game.table(), p, c)?)
        }
        (prevention, _) => prevention,
    };
    let [all_but, shield] =
        super::shields::partial(&found()).map(|c| c.filter(|_| for_counters.is_none()));
    let [for_mill, other_mill] = milled::offered(&found(), player);
    let for_shuffle = found().find(|c| matches!(c.change, Change::PreventForShuffle { .. }));
    let one_counter = |c: &Candidate<L::Slot>| matches!(c.change, Change::PreventForCounter { .. });
    let for_counter = found().find(one_counter);
    let other_counter = found().filter(one_counter).nth(1);
    if let Some(c) = for_counter {
        let spent = matches!(c.change, Change::PreventForCounter { prevents: true, .. });
        let rival = shield.or(for_mill).or(for_draw).or(other_counter);
        let rival = rival.or(for_counters).or(for_removal).or(prevention);
        let rival = rival.or(takes_all).or(for_shuffle).or(also);
        if redirect.is_none() && !(spent && rival.is_some()) {
            return Ok(for_counter);
        }
    }
    if redirect.is_none()
        && let Some(moves) = whole::moves_in_any_order(&found())
    {
        return Ok(Some(moves));
    }
    let multiplier =
        found().find(|c| matches!(c.change, Change::Multiply(_) | Change::MultiplyNext(_)));
    let plus = found().find(|c| matches!(c.change, Change::Plus(_)));
    let less = found().find(|c| matches!(c.change, Change::Less(_)));
    let least = found().find(|c| matches!(c.change, Change::AtLeast(_)));
    let exact = found().find(|c| matches!(c.change, Change::Exactly(_)));
    let most = found().find(|c| matches!(c.change, Change::AtMost(_)));
    let up_to = found().find(|c| matches!(c.change, Change::PreventUpTo(_)));
    let mut kinds = [
        also,
        prevention,
        all_but,
        shield,
        half.filter(|_| for_counters.is_none()),
        as_counters,
        others.first().copied(),
        destroys,
        for_mill,
        other_mill,
        for_shuffle,
        for_draw,
        for_counter,
        other_counter,
        less,
        multiplier,
        plus,
        least,
        exact,
        most.filter(|_| all_but.is_none()),
        up_to,
        for_counters,
        other_counters,
        half.filter(|_| for_counters.is_some()),
        for_removal,
        redirect,
        other_redirect,
    ];
    let mut offered = kinds.iter().flatten().copied();
    let (Some(first), Some(_)) = (offered.next(), offered.next()) else {
        // Damage that can't be prevented uses up a shield counter only if it is still there.
        let only = for_counters.or(as_counters).or(destroys).or(all_but);
        return Ok(only.or_else(|| found().next()));
    };
    // However much more damage it is, the permanent is destroyed instead.
    let no_less = |c: &Candidate<L::Slot>| {
        matches!(
            c.change,
            Change::DestroyInstead
                | Change::Multiply(_)
                | Change::Plus(_)
                | Change::AtLeast(_)
                | Change::AtMost(_)
        )
    };
    if destroys.is_some() && kinds.iter().flatten().all(no_less) {
        return Ok(destroys);
    }
    if let Some(shield) = prevention.or(shield)
        && shield.shown.is_none()
    {
        // Applied after it, a prevention leaves the source's controller no less damage.
        return Ok(also.or(Some(shield)));
    }
    // See CR 616.1. Show the source of a redirection separately from a replacement
    // on the chosen creature. If two redirections share a source, distinguish them by
    // the chosen creatures. The original recipient remains public if the source left.
    if redirect.is_some() {
        super::redirect_next::distinguish_redirects(&mut kinds, p.to);
    }
    let more = others.into_iter().skip(1).map(Some);
    let kinds: Vec<_> = kinds.into_iter().chain(more).collect();
    order::ask(game, p, &kinds, first)
}
