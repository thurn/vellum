//! "The next spell you cast this turn can't be countered", "... has improvise", and "... costs {1}
//! less to cast".
//!
//! Each is an entry of the Effects store on the player until end of turn, which the player's next
//! spell ends as it becomes cast ([`protect`]). The protection changes nothing while it is there,
//! since a player is no spell: the spell takes [`CANT_BE_COUNTERED`] on itself, so what happens
//! to it later reads it as any other spell that can't be countered. A keyword that pays with
//! objects ([`NEXT_SPELL_HAS`]) is in force for the player while the spell is paid for, as
//! "spells you cast have improvise" is, and ends with nothing more to do. A reduction of its cost
//! ([`NEXT_SPELL_COSTS_LESS`]) is in force in the same way while its total cost is determined, and
//! two of them both reduce it. One for the next spell of some kind, by an amount read as the effect
//! began ([`SpellCost::NextLessBy`]), waits for a spell its filter accepts ([`end_reductions`]).
//! One that says where the spell goes as it resolves is [`next_resolve`]'s.
//!
//! Implements: none. Whether a spell can be countered is asked in `continuous::rule_change`.

use vellum_card::{
    CANT_BE_COUNTERED, Castings, Governed, Keywords, NEXT_SPELL_COSTS_LESS, NEXT_SPELL_HAS,
    Players, SpellCost,
};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::reference::Spell;
use vellum_kernel::rule_changes::RuleKind;

use crate::card::Stop;
use crate::continuous::rule_change::{Spelled, accepts_spelled};
use crate::continuous::spell_cost::cast_from_its_zone;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::lasting::next_resolve;
use crate::state::{Continuous, Duration, RuleId, State, Subject, Zone};
use crate::table::GameTable;

/// The game's number for [`CANT_BE_COUNTERED`], if a card of it protects a spell.
fn protection(t: &GameTable) -> Option<RuleId> {
    t.rule_id(&CANT_BE_COUNTERED)
}

/// [`KeywordEffect::NextSpellCantBeCountered`](vellum_card::KeywordEffect::NextSpellCantBeCountered):
/// marks each player `players` names until end of turn. A player who is marked twice still
/// protects one spell.
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    let rule = protection(run.game().table)
        .expect("the card table numbers the rule change of every ability that protects a spell");
    mark(run, players, rule)
}

/// [`KeywordEffect::NextSpellHas`](vellum_card::KeywordEffect::NextSpellHas): each player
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
    mark(run, players, rule)
}

/// [`KeywordEffect::NextSpellCostsLess`](vellum_card::KeywordEffect::NextSpellCostsLess): the next spell this turn of each player `players` names
/// costs `less` generic mana less.
pub(super) fn costs_less<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    less: u8,
) -> Result<Outcome<L>, Stop> {
    let rule = (NEXT_SPELL_COSTS_LESS.get(usize::from(less).wrapping_sub(1)))
        .and_then(|rule| run.game().table.rule_id(rule))
        .expect("the card table numbers the rule change of every reduction of a next spell");
    mark(run, players, rule)
}

/// Starts `rule` on each player `players` names until end of turn.
fn mark<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    rule: RuleId,
) -> Result<Outcome<L>, Stop> {
    let named = run.scene().players(players);
    let (game, resolution) = run.resolving();
    let source = resolution.entry.card();
    for player in named.in_seat_order() {
        let change = Continuous::Rule(Subject::Player(player), rule);
        (game.state).start_effect(source, change, Duration::EndOfTurn)?;
    }
    Ok(run.outcome())
}

/// Ends the marks on `player`, who is casting `spell` from the zone `from`, as it becomes cast (see CR 601.2i),
/// whether or not the spell used them. The protection moves onto the spell and ends with it. A
/// keyword or a reduction was read as the spell was paid for (see CR 601.2f). Several marks of one kind all end with this spell
/// (see CR 611.2f): [`State::take_rule_from`] ends every holder of the rule.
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
    for rule in NEXT_SPELL_HAS.iter().chain(&NEXT_SPELL_COSTS_LESS) {
        if let Some(rule) = t.rule_id(rule) {
            s.take_rule_from(player, rule);
        }
    }
    end_reductions(s, t, player, spell);
    let Some(rule) = protection(t) else {
        return Ok(());
    };
    let Some(source) = s.take_rule_from(player, rule) else {
        return Ok(());
    };
    let change = Continuous::Rule(Subject::Object(spell.into()), rule);
    s.start_effect(source, change, Duration::Indefinite)
}

/// Ends each lower cost of `player`'s next spell of some kind ([`SpellCost::NextLessBy`]) whose
/// filter accepts `spell`, as it becomes cast (see CR 601.2i). Every effect that began one was
/// about this spell, since each began before it was cast (see CR 611.2f), so all of them end. One
/// whose filter refuses it goes on for a later spell.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn end_reductions<L: Layout>(s: &mut State<L>, t: &GameTable, player: Seat, spell: Spell<L>) {
    let started = s.started_rules_for(player);
    for id in started.common(t.rules_of(RuleKind::SpellCost)).iter() {
        let Governed::SpellCosts {
            spells,
            change: SpellCost::NextLessBy(_),
            ..
        } = t.rule(id).what
        else {
            continue;
        };
        let entry = s.stack().last().expect("the spell being cast");
        let face = t.def(entry.card()).face(entry.face());
        let x = entry.x.to_u64();
        let slot = spell.slot();
        // The spell is on the stack by now, so the options it was cast with say nothing more.
        let spelled = Spelled::of(s, t, player, slot, face, Castings::NONE);
        if accepts_spelled(spells, face, spelled.as_ref(), x)
            && cast_from_its_zone(s, t, player, slot, spells)
        {
            s.take_rule_from(player, id);
        }
    }
}
