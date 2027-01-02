//! The permanents of other players whose mana abilities a payment may activate, as sources that
//! removing counters pays for.
//!
//! Implements: none. Finds for `mana::rich` the sources that `mana::shared` lists.

use crate::card::{ManaCost, ObjectAbility};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{GameTable, removed_counter};

use super::{counter_repeats, push_repeated};
use crate::mana::firsts::FirstUse;
use crate::mana::limits::ExhaustUse;
use crate::mana::remembered::Paying;
use crate::mana::rich::{EvaluatedTerm, Extra, RichActivation};
use crate::mana::shared;
use crate::mana::sources::Lock;
use crate::mana::toll::Toll;

/// Adds to `extras` each mana ability that `player` may activate of a permanent they don't control,
/// but those `lock` stops. Each removes counters from its source, so a payment activates it as often
/// as the source has them: a counter pays once, however many players could remove it.
#[cold]
#[inline(never)]
pub(in crate::mana) fn collect_shared<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    lock: &Lock<L>,
    paying: Paying<L>,
    extras: &mut Vec<Extra<L>>,
) -> Result<(), Full> {
    // A payment that only some mana may make takes the mana of the player's own permanents.
    if paying.refuses_sources() {
        return Ok(());
    }
    for (slot, ability, a) in shared::abilities(s, t, player, lock) {
        let count = repeats(s, t, slot, ability, a);
        let mut terms = [EvaluatedTerm::default(); 8];
        let made = a.produces();
        terms[0] = EvaluatedTerm {
            kinds: crate::mana::recolored_kinds(s, t, player, made.colors),
            amount: made.amount.into(),
            uniform: made.amount > 1 && !made.colors.is_power_of_two(),
        };
        let activation = RichActivation {
            ability: Some(ability),
            original_kind: 0,
            replacement: None,
            price: ManaCost::NONE,
            terms,
            own_term_count: 1,
            term_count: 1,
            type_produced: 0u8.into(),
            consumed: false,
            untaps: false,
            restricted: false,
            rider: false,
            reserved: [0; crate::mana::KINDS],
            colored: false,
            conditional: a.condition().is_some(),
            limited: a.limit().is_once(),
            exerts: false,
            exhaust: ExhaustUse::of(s, t, slot, ability, a),
            first: FirstUse::None,
            removes: removed_counter(a),
            puts: None,
            counted: false,
            counts_others: false,
            doubles_unspent: 0,
            doubles_multiplier: 1,
            number: 0,
            spare: 0,
            fewer: false,
            x: 0,
            toll: Toll::NONE,
            damage: 0,
        };
        let count = u8::try_from(count).unwrap_or(u8::MAX);
        push_repeated(s, slot, count, false, vec![activation], extras)?;
    }
    Ok(())
}

/// How often the counters on the permanent in `slot` pay for `a`.
fn repeats<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &crate::card::Ability,
) -> u64 {
    let limit = s.activation_limit(t, ability, a);
    removed_counter(a).map_or(0, |removed| {
        counter_repeats(s, t, slot, (ability, limit), removed)
    })
}

/// The most mana that the permanents of other players make for `player`.
#[cold]
#[inline(never)]
pub(in crate::mana) fn most_made<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> u64 {
    let lock = crate::mana::sources::locked(s, t, player);
    shared::abilities(s, t, player, &lock).fold(0, |most: u64, (slot, ability, a)| {
        let made = u64::from(a.produces().amount);
        most.saturating_add(made.saturating_mul(repeats(s, t, slot, ability, a)))
    })
}
