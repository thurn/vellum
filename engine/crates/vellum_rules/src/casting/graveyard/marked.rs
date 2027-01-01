//! A permanent's permission for one spell each turn that says something of the spell or of the card it
//! was ([`vellum_card::Ability::marks_graveyard_cast`]): which permanent's a cast uses, found before the
//! card leaves the graveyard, and which cards one for only some of them accepts.
//!
//! Implements: none. Finds such permissions for casting legality.

use vellum_card::{Ability, EachTurnSays, Face, Words};
use vellum_kernel::reference::Spell;

use crate::card::ObjectAbility;
use crate::continuous::rule_change;
use crate::decision::Opt;
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Continuous, Duration, Memo, MoveReplacement, RuleId, State, Zone};
use crate::table::{Capability, GameTable};

/// Whether the permission `ability` of `player`'s is for the card in `card`: any card, or one in the
/// graveyard that its filter accepts ([`EachTurnSays::Among`]), as "cards in your graveyard that were
/// put there from anywhere other than the battlefield this turn" says. The graveyard is `player`'s own
/// unless the permission is for every one ([`super::among_all`]). Which spells it is for is asked apart.
pub(super) fn may_take<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    card: L::Slot,
    ability: &Ability,
    words: &Words,
) -> bool {
    match ability.graveyard_cast_says() {
        EachTurnSays::Among(cards) => {
            s.object(card).zone() == Zone::Graveyard
                && (ability.plays_among_graveyards().is_some()
                    || rule_change::plays_as_held(s, t, player, card))
                && cards.matches(s, t, card, player, words)
        }
        EachTurnSays::Nothing | EachTurnSays::EntersWith(_) | EachTurnSays::EntersTapped => {
            !super::among_all::is_foreign(s, t, player, card)
        }
    }
}

/// Whether the permission `ability`, the one at its index of the permanent in its slot, still accepts
/// `face` with the largest X there is, so that announcing a larger one never puts the spell out of its
/// reach.
#[cold]
#[inline(never)]
pub(super) fn whatever_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
    (slot, index, ability): (L::Slot, ObjectAbility, &Ability),
) -> bool {
    ability.graveyard_cast().is_some_and(|spells| {
        let words = s.ability_words(t, slot, index);
        crate::filter::matches_cast_face(spells, face, player, &words, u8::MAX)
    })
}

/// What lets a spell be cast from a graveyard, found while its card is still there.
#[derive(Clone, Copy)]
pub(crate) enum Under<L: Layout> {
    /// The first permission of a permanent that accepts the spell as it becomes cast, or none of these.
    Unsettled,
    Rule(RuleId),
    /// The permission of the permanent in this slot, used as the cast begins: one that says something
    /// of the spell or of the card, or the one its caster chose ([`super::which`]).
    Permanent(L::Slot),
    /// One for a spell of each permanent type, which its caster chose.
    EachType,
}

impl<L: Layout> Under<L> {
    /// The permanent whose permission it is, where its caster chose that of one.
    pub(in crate::casting) fn permanent(self) -> Option<L::Slot> {
        if let Under::Permanent(slot) = self {
            Some(slot)
        } else {
            None
        }
    }
}

/// What the cast `option` of a card still in a graveyard is cast under, if that is a permission of a
/// permanent or rule change (`permitted`): what its caster `chose`, or the rule change `player` relies
/// on ([`super::relied_on`]), or with no such rule change the permanent whose permission the cast uses
/// as it begins.
#[inline]
pub(in crate::casting) fn to_cast_under<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    option: Opt<L>,
    permitted: bool,
    chose: Option<Under<L>>,
) -> Under<L> {
    if !permitted {
        return Under::Unsettled;
    }
    if let Some(chose) = chose {
        return chose;
    }
    if let Some(rule) = super::rule_of_cast(s, t, player, option) {
        return Under::Rule(rule);
    }
    if t.can(Capability::MarksGraveyardCasts)
        && let Some(permitter) = permitter_of(s, t, player, option)
    {
        return Under::Permanent(permitter);
    }
    Under::Unsettled
}

/// Uses the permission of `permitter` for `spell`, just begun or becoming cast under it, if that is
/// one that says something of the spell ([`vellum_card::Ability::marks_graveyard_cast`]), starts what
/// it says, and says whether it is.
pub(super) fn use_marking<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permitter: L::Slot,
    spell: Spell<L>,
    card: L::Card,
) -> Result<bool, Full> {
    let marking = (s.abilities(t, permitter)).find(|(_, ability)| ability.marks_graveyard_cast());
    let Some((_, ability)) = marking else {
        return Ok(false);
    };
    #[cfg(debug_assertions)]
    crate::coverage::hit(ability);
    let says = ability.graveyard_cast_says();
    s.remember(permitter, Memo::CastFromGraveyard(None))?;
    match says {
        EachTurnSays::EntersWith(kind) => {
            crate::casting::exiled::begin_with_counters(s, spell, card, (kind, 1))?;
        }
        // The permanent the spell becomes reads this as it enters (see CR 614.1c).
        EachTurnSays::EntersTapped => {
            let tapped = Continuous::Move(spell.into(), MoveReplacement::EntersTapped);
            s.start_effect(card, tapped, Duration::Indefinite)?;
        }
        // It was about the card, which has left the graveyard.
        EachTurnSays::Among(_) => {}
        EachTurnSays::Nothing => {
            let source = s.definition(permitter).record(t).0;
            super::exile_afterwards(s, spell, source)?;
        }
    }
    Ok(true)
}

/// The permanent whose permission `player` uses as they begin the cast `option` of a card still in their
/// graveyard, if it says something of the spell or the card. Nothing in such a permission's filter
/// turns on X, so it is settled now: the permanent may leave the battlefield to pay for the spell, and
/// another of its kind keeps its own use.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn permitter_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    option: Opt<L>,
) -> Option<L::Slot> {
    let Opt::Cast { slot, how } = option else {
        return None;
    };
    let (face, costs) = how.parts();
    let face = s.copiable(slot).turned(t, face).face(t);
    let x = super::least_x(s, t, player, face, costs);
    super::permitter(s, t, player, slot, face, x)
        .filter(|&permitter| (s.abilities(t, permitter)).any(|(_, a)| a.marks_graveyard_cast()))
}
