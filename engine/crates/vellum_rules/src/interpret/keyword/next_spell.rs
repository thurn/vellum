//! "The next spell you cast this turn can't be countered", "... has improvise", "... costs {1}
//! less to cast", "... can be cast as though it had flash", "... can be cast without paying its
//! mana cost", and "... has storm".
//!
//! Each is an entry of the Effects store on the player until end of turn, which the player's next
//! spell ends as it becomes cast ([`protect`]). The protection changes nothing while it is there,
//! since a player is no spell: the spell takes [`CANT_BE_COUNTERED`] on itself, so what happens
//! to it later reads it as any other spell that can't be countered. A keyword that pays with
//! objects ([`NEXT_SPELL_HAS`]) is in force for the player while the spell is paid for and while
//! its cast triggers are matched, as "spells you cast have improvise" is. A reduction of its cost
//! ([`NEXT_SPELL_COSTS_LESS`]) is in force in the same way while its total cost is determined, and
//! two of them both reduce it. One for the next spell of some kind, by an amount read as the effect
//! began ([`vellum_card::SpellCost::NextLessBy`]), undaunted for such a spell
//! ([`vellum_card::SpellCost::NextUndaunted`]) and affinity for it
//! ([`vellum_card::SpellCost::NextAffinity`]) wait for a spell its filter accepts
//! ([`end_reductions`]).
//! So does a permission to cast the next spell of some kind as though it had flash
//! ([`NextSpellFlash`]), which keeps with it what else is said of that spell ([`Riders`]).
//! One that gives the next spell of some kind storm ([`storm`]) is such a mark too, and the ability
//! triggers as the spell takes it.
//! One to cast it without paying its mana cost ([`free`]) waits for such a spell too.
//! One that says where the spell goes as it resolves is [`next_resolve`]'s.
//!
//! Implements: none. Whether a spell can be countered is asked in `continuous::rule_change`.

use vellum_card::{
    Amount, CANT_BE_COUNTERED, Castings, ChosenKind, CounterKind, Filter, Governed, KeywordEffect,
    Keywords, NEXT_SPELL_COSTS_LESS, NEXT_SPELL_HAS, NEXT_SPELL_LIFE_COST, NEXT_SPELL_REDUCTION,
    NextSpellEffect, NextSpellFlash, Objects, Players, RuleChange,
};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::chosen::{CARD_TYPES, ChosenValue};
use vellum_kernel::reference::Spell;
use vellum_kernel::rule_changes::RuleKind;

use crate::card::Stop;
use crate::continuous::rule_change::{Spelled, accepts_spelled};
use crate::continuous::spell_cost::cast_from_its_zone;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::damage::ability_of;
use crate::replacement::lasting::next_resolve;
use crate::stack::trigger;
use crate::state::{
    AbilityRef, Continuous, Duration, LastingReplacement, LastingReplacementAt, ObjectRef,
    PendingTrigger, RuleId, State, Subject, TriggerInfo, TriggeredAbility, Zone,
};
use crate::table::GameTable;
use vellum_kernel::memos::ObjectMarks;

/// The game's number for [`CANT_BE_COUNTERED`], if a card of it protects a spell.
fn protection(t: &GameTable) -> Option<RuleId> {
    t.rule_id(&CANT_BE_COUNTERED)
}

/// Carries out one [`NextSpellEffect`], the one that `keyword` holds. The turn store finds a
/// granted cascade again by the address of `keyword` in its ability.
pub(super) fn next_spell<L: Layout>(
    run: &mut Run<'_, '_, L>,
    keyword: &KeywordEffect,
    effect: NextSpellEffect,
) -> Result<Outcome<L>, Stop> {
    match effect {
        NextSpellEffect::NextSpellCantBeCountered(players) => instruction(run, players),
        NextSpellEffect::NextSpellHas(players, keyword) => give(run, players, keyword),
        NextSpellEffect::NextSpellCostsLess(players, less) => costs_less(run, players, less),
        NextSpellEffect::NextSpellFree(players, rule) => free(run, players, rule),
        NextSpellEffect::NextSpellMayFlash(next) => may_flash(run, next),
        NextSpellEffect::NextSpellHasStorm(players, mark) => storm(run, players, mark),
        NextSpellEffect::NextSpellReduction(amount) => reduction(run, amount),
        NextSpellEffect::NextSpellLifeCost => life_cost(run),
        NextSpellEffect::NextSpellCascade(_) => Ok(cascade(run, keyword, Players::You)?),
        NextSpellEffect::NextCascadeFor(players) => Ok(cascade(run, keyword, players)?),
    }
}

/// [`vellum_card::NextSpellEffect::NextSpellCantBeCountered`]:
/// marks each player `players` names until end of turn. A player who is marked twice still
/// protects one spell.
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    let rule = protection(run.game().table)
        .expect("the card table numbers the rule change of every ability that protects a spell");
    mark(run, players, |player| Continuous::Rule(player, rule))
}

/// [`KeywordEffect::CantBeCountered`](vellum_card::KeywordEffect::CantBeCountered): puts each of
/// `spells` that is still on the stack under [`CANT_BE_COUNTERED`]. The effect has no duration
/// of its own (see [CR 611.2a]): "If no duration is stated, it lasts until the end of the game."
/// It ends all the same as the spell leaves the stack, since it is about that object alone
/// (see [CR 400.7]): "An object that moves from one zone to another becomes a new object with no
/// memory of, or relation to, its previous existence." A copy of the spell is another object, and
/// is not under it.
///
/// [CR 611.2a]: https://yawgatog.com/resources/magic-rules/#R6112a
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
#[cold]
#[inline(never)]
pub(super) fn protect_now<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spells: Objects,
) -> Result<Outcome<L>, Stop> {
    let rule = protection(run.game().table)
        .expect("the card table numbers the rule change of every ability that protects a spell");
    let named = run.scene().objects(spells);
    for slot in named.one_per_stack().sorted(|slot| slot) {
        if run.state().object(slot).zone() != Zone::Stack {
            continue;
        }
        let (game, resolution) = run.resolving();
        let source = resolution.entry.card();
        let subject = Subject::Object(game.state.object_ref(slot));
        (game.state).start_effect(
            source,
            Continuous::Rule(subject, rule),
            Duration::Indefinite,
        )?;
    }
    Ok(run.outcome())
}

/// [`vellum_card::NextSpellEffect::NextSpellHas`]: each player
/// `players` names has `keyword` on their next spell this turn.
pub(super) fn give<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    keyword: Keywords,
) -> Result<Outcome<L>, Stop> {
    let rule = (NEXT_SPELL_HAS.iter())
        .find(|rule| {
            matches!(rule.what, Governed::GrantPayment { keyword: given, .. } if given == keyword)
        })
        .and_then(|rule| run.game().table.rule_id(rule))
        .expect("the card table numbers the rule change of every keyword a next spell is given");
    mark(run, players, |player| Continuous::Rule(player, rule))
}

/// [`vellum_card::NextSpellEffect::NextSpellCostsLess`]: the next spell this turn of each
/// player `players` names costs `less` generic mana less.
pub(super) fn costs_less<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    less: u8,
) -> Result<Outcome<L>, Stop> {
    let rule = (NEXT_SPELL_COSTS_LESS.get(usize::from(less).wrapping_sub(1)))
        .and_then(|rule| run.game().table.rule_id(rule))
        .expect("the card table numbers the rule change of every reduction of a next spell");
    mark(run, players, |player| Continuous::Rule(player, rule))
}

/// [`NextSpellEffect::NextSpellReduction`]: reduces the controller's next spell this turn by the
/// resolved generic amount (see CR 601.2f, see CR 611.2a), with no cap at five.
pub(super) fn reduction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    amount: Amount,
) -> Result<Outcome<L>, Stop> {
    let by = run.scene().amount(amount)?.to_u32_saturating();
    if by == 0 {
        return Ok(run.outcome());
    }
    let rule = (run.game().table)
        .rule_id(&NEXT_SPELL_REDUCTION)
        .expect("the card table numbers the rule change of every next-spell reduction");
    mark(run, Players::You, |player| {
        Continuous::RuleBy(player, rule, by)
    })
}

/// The nonzero number of a mark for paying life equal to mana value on the next spell.
const LIFE_COST: u32 = 1;

/// [`NextSpellEffect::NextSpellLifeCost`]: offers life equal to mana value instead of the
/// controller's next spell's mana cost this turn (see CR 118.9, see CR 611.2a).
pub(super) fn life_cost<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let rule = (run.game().table)
        .rule_id(&NEXT_SPELL_LIFE_COST)
        .expect("the card table numbers the rule change of every next-spell life cost");
    mark(run, Players::You, |player| {
        Continuous::RuleBy(player, rule, LIFE_COST)
    })
}

/// [`NextSpellEffect::NextSpellCascade`] and [`NextSpellEffect::NextCascadeFor`]: gives the next
/// matching spell each player `players` names casts this turn cascade (see CR 702.85a, see
/// CR 611.2a). Kept in the turn store until a matching spell is cast or the turn ends.
#[cold]
#[inline(never)]
pub(super) fn cascade<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &KeywordEffect,
    players: Players,
) -> Result<Outcome<L>, Full> {
    let (card, face, ability) = run.resolution().text();
    let part = ability_of(run.game().table, card, face, ability)
        .and_then(|ability| ability.next_cascade_part(effect))
        .expect("the instruction is in the ability it came from");
    let named = run.scene().players(players);
    let (game, resolution) = run.resolving();
    let replacement = LastingReplacement {
        face,
        ability,
        part,
        words: resolution.kept_words(game)?,
    };
    for player in named.in_seat_order() {
        let waits = Continuous::Replacing(player, replacement);
        (game.state).start_effect(card, waits, Duration::EndOfTurn)?;
    }
    Ok(run.outcome())
}

/// What a mark for the next spell of some kind says of that spell besides, kept as the
/// number of its rule change ([`Continuous::RuleBy`]). The number is never 0, so that a mark is
/// told from a permission for every spell of the turn, which has none.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Riders {
    /// "That spell can't be countered."
    cant_be_countered: bool,
    /// "That creature enters with an additional [kind] counter on it."
    enters_with: Option<CounterKind>,
    /// "[That spell] has storm."
    storm: bool,
    /// Chosen creature type of the source that made the mark, when its filter asks for it.
    chosen_type: Option<u8>,
}

impl Riders {
    /// Set in the number of every mark.
    const MARK: u32 = 1;
    const CANT_BE_COUNTERED: u32 = 1 << 1;
    const STORM: u32 = 1 << 2;
    /// Where the kind of counter starts: its place in [`CounterKind::ALL`] counted from 1, or 0.
    const COUNTER: u32 = 8;
    /// Where the high byte of the counter's number is, apart from its low byte so that a mark
    /// of one of the first 255 kinds keeps the number it had, and the position its hash.
    const COUNTER_HIGH: u32 = 24;
    /// Where the chosen creature type starts: its number counted from 1, or 0.
    const CHOSEN_TYPE: u32 = 16;

    fn to_number(self) -> u32 {
        let protected = if self.cant_be_countered {
            Riders::CANT_BE_COUNTERED
        } else {
            0
        };
        let storm = if self.storm { Riders::STORM } else { 0 };
        let counter = self.enters_with.map_or(0, |kind| kind as u32 + 1);
        let chosen = self.chosen_type.map_or(0, |num| u32::from(num) + 1);
        Riders::MARK
            | protected
            | storm
            | ((counter & 0xff) << Riders::COUNTER)
            | ((counter >> 8) << Riders::COUNTER_HIGH)
            | (chosen << Riders::CHOSEN_TYPE)
    }

    /// The riders of the mark with this number.
    fn of_number(number: u32) -> Self {
        let low = (number >> Riders::COUNTER) & 0xff;
        let high = (number >> Riders::COUNTER_HIGH) & 0xff;
        let counter = usize::try_from(low | (high << 8)).expect("a counter kind is small");
        let chosen = (number >> Riders::CHOSEN_TYPE) & 0xff;
        Riders {
            cant_be_countered: number & Riders::CANT_BE_COUNTERED != 0,
            enters_with: (counter.checked_sub(1)).map(|index| CounterKind::ALL[index]),
            storm: number & Riders::STORM != 0,
            chosen_type: chosen.checked_sub(1).and_then(|n| u8::try_from(n).ok()),
        }
    }
}

/// Whether `filter` asks for the source's chosen creature type.
pub(crate) fn names_chosen_creature_type(filter: Filter) -> bool {
    if filter == Filter::Chosen(vellum_card::ChosenKind::CreatureType) {
        true
    } else if let Filter::All(parts) = filter {
        parts.iter().any(|&p| names_chosen_creature_type(p))
    } else {
        false
    }
}

/// The chosen creature type encoded in a flash mark's number, if any.
pub(crate) fn chosen_type_of_mark(number: u32) -> Option<u8> {
    Riders::of_number(number).chosen_type
}

/// The value of `kind` that the source of the resolving ability chose, or that it had chosen as it
/// last existed on the battlefield if it has left (see [CR 608.2h]): "if it's no longer in that zone
/// ... the effect uses the object's last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
fn chosen_by_source<L: Layout>(
    run: &mut Run<'_, '_, L>,
    kind: ChosenKind,
) -> Option<ChosenValue<L>> {
    let source = run.resolution().entry.source()?;
    let s = run.state();
    if s.is_current(source) {
        s.chosen_of(source.slot, kind)
    } else {
        s.last_known(source)?.chosen_of(kind)
    }
}

/// [`vellum_card::NextSpellEffect::NextSpellMayFlash`]: marks each
/// player `next` names until end of turn. While the mark lasts, its rule change lets them cast
/// such a spell any time they could cast an instant, as Vedalken Orrery's does.
pub(super) fn may_flash<L: Layout>(
    run: &mut Run<'_, '_, L>,
    next: NextSpellFlash,
) -> Result<Outcome<L>, Stop> {
    let chosen_type = if let Governed::CastSpells(spells) = next.flash.what
        && names_chosen_creature_type(spells)
    {
        let chosen = chosen_by_source(run, ChosenKind::CreatureType);
        let Some(ChosenValue::CreatureType(Some(num))) = chosen else {
            return Ok(Outcome::NOTHING);
        };
        Some(num)
    } else {
        None
    };
    let rule = (run.game().table)
        .rule_id(next.flash)
        .expect("the card table numbers the rule change of every spell given flash");
    let riders = Riders {
        cant_be_countered: next.cant_be_countered,
        enters_with: next.enters_with,
        storm: false,
        chosen_type,
    };
    mark(run, next.players, |player| {
        Continuous::RuleBy(player, rule, riders.to_number())
    })
}

/// [`vellum_card::NextSpellEffect::NextSpellHasStorm`]: marks each
/// player `players` names until end of turn. The next spell they cast that the mark accepts has
/// storm ([`take_flash`]).
pub(super) fn storm<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    spells: &'static RuleChange,
) -> Result<Outcome<L>, Stop> {
    let rule = (run.game().table)
        .rule_id(spells)
        .expect("the card table numbers the rule change of every spell given storm");
    let riders = Riders {
        cant_be_countered: false,
        enters_with: None,
        storm: true,
        chosen_type: None,
    };
    mark(run, players, |player| {
        Continuous::RuleBy(player, rule, riders.to_number())
    })
}

/// Has storm of `spell`, the last on the stack, trigger as `player` casts it (see CR 702.40a): "When
/// you cast this spell, copy it for each other spell that was cast before it this turn." The spell
/// was counted before this, as it became cast, and the trigger carries how many came before it. The
/// spell is the source, and its caster controls the ability.
fn storm_triggers<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    spell: Spell<L>,
) -> Result<(), Full> {
    let object = spell.into();
    let entry = s.stack().last().expect("the spell being cast");
    let of = AbilityRef {
        source: Some(object),
        card: entry.card(),
        face: entry.face(),
        ability: TriggeredAbility::given_storm(),
        controller: player.into(),
    };
    let before = crate::casting::cast_before(s, t)?;
    let pending = PendingTrigger {
        of,
        info: TriggerInfo::new(Some(object), player, before),
        words: None,
        batch: Default::default(),
    };
    trigger::enqueue(s, t, pending)
}

/// The number of a mark for a free spell ([`Continuous::RuleBy`]), which tells it from a permission
/// for every such spell of the turn, which has none.
const FREE: u32 = 1;

/// [`vellum_card::NextSpellEffect::NextSpellFree`]: marks each player
/// `players` names until end of turn. While the mark lasts, its rule change offers them the
/// alternative cost of no mana for such a spell, as Omniscience's does. For "the next spell ... of the
/// chosen type" the mark is that of the card type the ability's source chose
/// ([`vellum_card::NEXT_SPELL_OF_TYPE_FREE`]), and with none chosen nobody is marked.
pub(super) fn free<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    free: &'static RuleChange,
) -> Result<Outcome<L>, Stop> {
    let free = if vellum_card::effect::names_chosen_card_type(free) {
        let Some(ChosenValue::CardType(n)) = chosen_by_source(run, ChosenKind::CardType) else {
            return Ok(Outcome::NOTHING);
        };
        vellum_card::next_spell_of_type_free_rule(CARD_TYPES[usize::from(n)].0)
            .expect("a rule change for each card type")
    } else {
        free
    };
    let rule = (run.game().table)
        .rule_id(free)
        .expect("the card table numbers the rule change of every free next spell");
    mark(run, players, |player| {
        Continuous::RuleBy(player, rule, FREE)
    })
}

/// Starts the change `on` makes of each player `players` names until end of turn.
fn mark<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    on: impl Fn(Subject<L>) -> Continuous<L>,
) -> Result<Outcome<L>, Stop> {
    let named = run.scene().players(players);
    let (game, resolution) = run.resolving();
    let source = resolution.entry.card();
    for player in named.in_seat_order() {
        let change = on(Subject::Player(player));
        (game.state).start_effect(source, change, Duration::EndOfTurn)?;
    }
    Ok(run.outcome())
}

/// Ends the marks other than payment keyword grants on `player` as `spell`, which they are
/// casting from `from`, becomes cast (see CR 601.2i). The protection moves onto the spell and
/// ends with it. A cost reduction was read as the total cost was determined (see CR 601.2f).
/// Several marks of one kind all end with this spell (see CR 611.2f):
/// [`State::take_rule_from`] ends every holder of the rule.
#[cold]
#[inline(never)]
pub(crate) fn protect<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    spell: Spell<L>,
    from: Zone,
) -> Result<(), Full> {
    next_resolve::cast(s, t, player, spell, from)?;
    for rule in &NEXT_SPELL_COSTS_LESS {
        if let Some(rule) = t.rule_id(rule) {
            s.take_rule_from(player, rule);
        }
    }
    if let Some(rule) = t.rule_id(&NEXT_SPELL_LIFE_COST) {
        s.take_rule_from(player, rule);
    }
    end_reductions(s, t, player, spell);
    end_free(s, t, player, spell);
    take_flash(s, t, player, spell)?;
    take_cascade(s, t, player, spell)?;
    let Some(rule) = protection(t) else {
        return Ok(());
    };
    let Some(source) = s.take_rule_from(player, rule) else {
        return Ok(());
    };
    let change = Continuous::Rule(Subject::Object(spell.into()), rule);
    s.start_effect(source, change, Duration::Indefinite)
}

/// Ends the payment keyword grants for `player` after matching the cast event.
/// See [CR 601.2i]: "Any abilities that trigger when a spell is cast or put onto the stack
/// trigger at this time." Those abilities can read the spell's granted keywords even if the
/// player paid entirely with mana.
///
/// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
#[cold]
#[inline(never)]
pub(crate) fn end_payment_grants<L: Layout>(s: &mut State<L>, t: &GameTable, player: Seat) {
    for rule in &NEXT_SPELL_HAS {
        if let Some(rule) = t.rule_id(rule) {
            s.take_rule_from(player, rule);
        }
    }
}

/// Ends each lower cost of `player`'s next spell of some kind
/// ([`SpellCost::is_of_the_next_spell`](vellum_card::SpellCost::is_of_the_next_spell)) whose
/// filter accepts `spell`, as it becomes cast (see CR 601.2i). Every effect that began one was
/// about this spell, since each began before it was cast (see CR 611.2f), so all of them end. One
/// whose filter refuses it goes on for a later spell.
fn end_reductions<L: Layout>(s: &mut State<L>, t: &GameTable, player: Seat, spell: Spell<L>) {
    let started = s.started_rules_for(player);
    for id in started.common(t.rules_of(RuleKind::SpellCost)).iter() {
        let Governed::SpellCosts { spells, change, .. } = t.rule(id).what else {
            continue;
        };
        if change.is_of_the_next_spell() && is_one_of(s, t, player, spell, spells) {
            s.take_rule_from(player, id);
        }
    }
}

/// Ends each mark of `player` for a free spell ([`free`]) that `spell` is one of the spells of, as it
/// becomes cast (see CR 601.2i), whatever was paid for it. All of them were about this spell (see
/// CR 611.2f). A mark for another kind of spell stays.
fn end_free<L: Layout>(s: &mut State<L>, t: &GameTable, player: Seat, spell: Spell<L>) {
    let started = s.started_rules_for(player);
    for id in started.common(t.rules_of(RuleKind::AlternativeCost)).iter() {
        let Governed::AlternativeCost { spells, .. } = t.rule(id).what else {
            continue;
        };
        if is_one_of(s, t, player, spell, spells) {
            while s.take_numbered_rule_from(player, id).is_some() {}
        }
    }
}

/// Whether `spell`, which `player` is casting and which is the last on the stack, is one of
/// `spells`.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn is_one_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: Spell<L>,
    spells: Filter,
) -> bool {
    let entry = s.stack().last().expect("the spell being cast");
    let face = t.def(entry.card()).face(entry.face());
    let x = entry.x.to_u64();
    let slot = spell.slot();
    // The spell is on the stack by now, so the options it was cast with say nothing more.
    let spelled = Spelled::of(s, t, player, slot, face, Castings::NONE);
    accepts_spelled(spells, face, spelled.as_ref(), x)
        && cast_from_its_zone(s, t, player, slot, spells)
}

/// Moves onto `spell` what each mark of `player` for a spell of its kind says of it
/// ([`Riders`]), as it becomes cast (see CR 601.2i), and ends those marks: the spell was the next
/// one for all of them (see CR 611.2f), even if it could have been cast without flash. Each mark
/// gives a counter or a storm of its own (see CR 702.40b). A mark for another kind of spell stays.
fn take_flash<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    spell: Spell<L>,
) -> Result<(), Full> {
    let started = s.started_rules_for(player);
    let marks =
        (t.rules_of(RuleKind::CastAsInstant).iter()).chain(t.rules_of(RuleKind::CastMarked).iter());
    for id in marks.filter(|&id| started.contains(id)) {
        let Governed::CastSpells(spells) = t.rule(id).what else {
            continue;
        };
        if names_chosen_creature_type(spells) {
            take_chosen_type_flash(s, t, player, spell, id, spells)?;
            continue;
        }
        if !is_one_of(s, t, player, spell, spells) {
            continue;
        }
        while let Some((source, number)) = s.take_numbered_rule_from(player, id) {
            apply_flash_riders(s, t, player, spell, source, number)?;
        }
    }
    Ok(())
}

#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn take_chosen_type_flash<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    spell: Spell<L>,
    id: vellum_kernel::rule_changes::RuleId,
    spells: Filter,
) -> Result<(), Full> {
    let entry = s.stack().last().expect("the spell being cast");
    let face = t.def(entry.card()).face(entry.face());
    let x = entry.x.to_u64();
    let slot = spell.slot();
    if !cast_from_its_zone(s, t, player, slot, spells) {
        return Ok(());
    }
    let spelled = Spelled::of(s, t, player, slot, face, Castings::NONE);
    while let Some((source, number)) = s.take_matching_numbered_rule_from(player, id, &|number| {
        chosen_type_of_mark(number).is_some_and(|chosen| {
            crate::continuous::rule_change::accepts_with_chosen_type(
                t,
                spells,
                face,
                spelled.as_ref(),
                x,
                chosen,
            )
        })
    }) {
        apply_flash_riders(s, t, player, spell, source, number)?;
    }
    Ok(())
}

fn apply_flash_riders<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    spell: Spell<L>,
    source: L::Card,
    number: u32,
) -> Result<(), Full> {
    let riders = Riders::of_number(number);
    if riders.cant_be_countered
        && let Some(rule) = protection(t)
    {
        let change = Continuous::Rule(Subject::Object(spell.into()), rule);
        s.start_effect(source, change, Duration::Indefinite)?;
    }
    if let Some(kind) = riders.enters_with {
        let change = Continuous::EntersWith(spell, kind, L::Count::from(1));
        s.start_effect(source, change, Duration::Indefinite)?;
    }
    if riders.storm {
        storm_triggers(s, t, player, spell)?;
    }
    Ok(())
}

/// Consumes each pending [`NextSpellEffect::NextSpellCascade`] grant on `player` whose filter
/// matches `spell`, and enqueues one cascade trigger per grant (see CR 603.2, see CR 702.85a).
fn take_cascade<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    spell: Spell<L>,
) -> Result<(), Full> {
    if !s.has_lasting_replacements() {
        return Ok(());
    }
    let matches_at = |s: &State<L>| {
        (s.lasting_replacements())
            .find(|at| {
                at.player == player
                    && cascade_filter(t, at)
                        .is_some_and(|spells| is_one_of(s, t, player, spell, *spells))
            })
            .map(|at| (at.source, at.timestamp))
    };
    while let Some((source, timestamp)) = matches_at(s) {
        s.use_up_lasting_replacement(source, timestamp);
        cascade_triggers(s, t, player, spell)?;
        // Nothing else says this spell has cascade (see CR 702.85a).
        s.mark(ObjectRef::from(spell).slot, ObjectMarks::SPELL_CASCADE)?;
    }
    Ok(())
}

fn cascade_filter<L: Layout>(
    t: &GameTable,
    at: &LastingReplacementAt<L>,
) -> Option<&'static Filter> {
    ability_of(t, at.source, at.effect.face, at.effect.ability)?.next_cascade_at(at.effect.part)
}

/// Enqueues one cascade trigger for `spell` (see CR 702.85a): "When you cast this spell, exile
/// cards from the top of your library until you exile a nonland card whose mana value is less than
/// this spell's mana value."
fn cascade_triggers<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    spell: Spell<L>,
) -> Result<(), Full> {
    let object = spell.into();
    let entry = s.stack().last().expect("the spell being cast");
    let of = AbilityRef {
        source: Some(object),
        card: entry.card(),
        face: entry.face(),
        ability: TriggeredAbility::given_cascade(),
        controller: player.into(),
    };
    let pending = PendingTrigger {
        of,
        info: TriggerInfo::new(Some(object), player, L::Count::from(0)),
        words: None,
        batch: Default::default(),
    };
    trigger::enqueue(s, t, pending)
}
