//! What a spell that costs less for each object given up offers: which objects may be chosen
//! next, in which order they are given up, and why none can be.
//!
//! Implements: none. The casting of a reduced cost, which the parent module describes.

use super::*;

/// The permanents among `among` that could make mana by leaving the battlefield: by their own
/// mana ability ([`moves_itself`]), as an untapped Treasure, or as what an outlet mana ability
/// of the player sacrifices. Each pays for the spell or is sacrificed for it, not both.
pub(in crate::casting) fn spendable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    among: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let own = among.filter(|slot| moves_itself(s, t, slot) && !s.object(slot).is_tapped());
    own | (among & outlet_fodder(s, t, player, takes_away))
}

/// The permanents among `chosen`, chosen to be sacrificed for the spell, that the payment may
/// not spend, since each must still be there to be sacrificed (see CR 601.2h): those a mana
/// ability would move.
pub(in crate::casting) fn held<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    chosen: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    chosen.filter(|slot| moves_itself(s, t, slot))
        | (chosen & outlet_fodder(s, t, player, takes_away))
}

/// Whether a cost's `action` takes a permanent off the battlefield.
pub(in crate::casting) fn takes_away(action: CostAction) -> bool {
    matches!(action, CostAction::Sacrifice | CostAction::Exile)
}

/// The objects that a mana ability of another permanent `player` controls could take as its cost
/// by an action that `takes` accepts, as "Sacrifice a creature: Add one mana of any color."
/// sacrifices one.
pub(in crate::casting) fn outlet_fodder<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    takes: fn(CostAction) -> bool,
) -> Bitboard<L::Slot> {
    let mut fodder = Bitboard::EMPTY;
    if !t.can(Capability::PricedMana) {
        return fodder;
    }
    let mine = (s.in_zone(Zone::Battlefield)).filter(|slot| s.controller(slot) == player);
    for outlet in mine.one_per_stack().sorted(|slot| slot) {
        for (_, ability) in s.abilities(t, outlet) {
            let ways = outlet_part(ability).into_iter().flat_map(OutletCost::ways);
            for (action, part) in ways.filter(|(action, _)| takes(*action)) {
                fodder |= parts::candidates(s, t, player, outlet, action, &part);
            }
        }
    }
    fodder
}

/// `spendable` in the order to give them up in, so that the mana that is hardest to replace is
/// kept longest: what only an outlet spends, then what pays mana to make mana, then the rest.
pub(in crate::casting) fn cheapest_first<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spendable: Bitboard<L::Slot>,
) -> Vec<L::Slot> {
    let mut order: Vec<L::Slot> = spendable
        .one_per_stack()
        .sorted(|slot| slot)
        .into_iter()
        .collect();
    vellum_kernel::sorting::by_key(&mut order, |&slot| {
        let mut moving = s
            .abilities(t, slot)
            .filter(|(_, a)| moves_its_source(a))
            .peekable();
        if moving.peek().is_none() {
            0
        } else if moving.all(|(_, a)| !a.cost().mana.is_zero()) {
            1
        } else {
            2
        }
    });
    order
}

/// Whether the spell can be paid for by giving up `free`, which takes no mana away, and then
/// as many of `spendable` as it takes, one after another.
pub(in crate::casting) fn completes<L: Layout>(
    free: Bitboard<L::Slot>,
    spendable: &[L::Slot],
    mut payable: impl FnMut(Bitboard<L::Slot>) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let mut set = free;
    if payable(set)? {
        return Ok(true);
    }
    for &slot in spendable {
        if !set.contains(slot) {
            set.insert(slot);
            if payable(set)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// `payability` with the objects in `kept` left out of the payment, which the cost pays with by
/// `action`: convoke can't tap a creature that the cost taps.
pub(in crate::casting) fn keeping<L: Layout>(
    payability: Payability<L>,
    action: CostAction,
    kept: Bitboard<L::Slot>,
) -> Payability<L> {
    if matches!(action, CostAction::Tap) {
        payability.tapping(kept)
    } else {
        payability.excluding(kept)
    }
}

/// The casting `c` with the reduction the objects `chosen` give its spell, the same for each.
pub(in crate::casting) fn reduced_by_giving<L: Layout>(
    s: &State<L>,
    c: &Casting<L>,
    gives: Gives,
    chosen: Bitboard<L::Slot>,
) -> Result<Casting<L>, Full> {
    let by = u64::from(gives.what.less).saturating_mul(s.each_token(chosen).count());
    let mut reduced = *c;
    reduced.activation_reduction = L::Mana::try_from_u64(by).ok_or(Full::here())?;
    Ok(reduced)
}

/// Whether the casting `c` of `entry` can be paid for with `chosen` given up, and `raise` more
/// mana for what it targets. A permanent to sacrifice may still tap for mana first (see
/// CR 601.2g), unless its mana ability would move it.
pub(in crate::casting) fn payable_giving<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    gives: Gives,
    chosen: Bitboard<L::Slot>,
    raise: i64,
) -> Result<bool, Full> {
    let reduced = reduced_by_giving(s, c, gives, chosen)?;
    let cost = total_cost_raised(s, t, entry, &reduced, 0, raise)?;
    let kept = gives.held(s, t, c.player, chosen);
    keeping(Payability::of(s, t, entry), gives.what.action, kept)
        .covers(s, t, &reduced, entry, cost)
}

/// The objects that may be chosen next: those with which the spell can still be paid for,
/// giving up as well every other one that keeps its mana and as many of the rest as it takes
/// ([`completes`]). So the casting can always be completed.
pub(in crate::casting) fn offered<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    gives: Gives,
    chosen: Bitboard<L::Slot>,
    left: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Full> {
    let payable = |set| payable_giving(s, t, c, top(s), gives, set, 0);
    if gives.what.zone == Zone::Graveyard {
        return offered_from_graveyard(s, t, c, gives, chosen, left, &payable);
    }
    if payable(chosen | left)? {
        return Ok(left);
    }
    let spend = gives.spendable(s, t, c.player, left);
    let free = left & !spend;
    let order = gives.cheapest_first(s, t, spend);
    let mut able = Bitboard::EMPTY;
    if !free.is_empty() && completes::<L>(chosen | free, &order, payable)? {
        able |= free;
    }
    for &candidate in &order {
        let mut set = chosen | free;
        set.insert(candidate);
        if completes::<L>(set, &order, payable)? {
            able.insert(candidate);
        }
    }
    Ok(able)
}

/// The question of one more object to give up, with the end once the cost can be paid as it
/// stands. A sacrifice's count names the kind of permanent for the prompt's words: the card
/// types of a filter of types, [`u16::MAX`] for nonland permanents and [`u16::MAX`] - 1 for any
/// other. A tap's count is 0, unlike that of a cost that taps an exact number.
/// Until the end is offered it asks for one, so that a pick of it answers.
pub(in crate::casting) fn giving_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    gives: Gives,
) -> Result<Decision<L>, Full> {
    let spell = top(s).spell().expect("a spell");
    let chosen = s.reductions_chosen(spell);
    let left = gives.candidates(s, t, c.player, spell.slot) & !chosen;
    let able = crate::engine::collapse(s, offered(s, t, c, gives, chosen, left)?);
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    if matches!(gives.what.action, CostAction::Exile) {
        // Cards in a hand are in the order of their cards, as the randomness of the game chose
        // their slots.
        for &slot in s.in_game_order(t, able)?.as_slice() {
            list.push(Opt::Object(slot))?;
        }
    } else {
        for slot in able.one_per_stack().sorted(|slot| slot) {
            list.push(Opt::Object(slot))?;
        }
    }
    let done = payable_giving(s, t, c, top(s), gives, chosen, 0)?;
    if done {
        list.push(Opt::Done)?;
    }
    let prompt = if matches!(gives.what.action, CostAction::Exile) {
        Prompt::new(Purpose::ExileCost)
    } else if matches!(gives.what.action, CostAction::Tap) {
        Prompt::new(Purpose::TapCost)
    } else {
        let kind = if let Filter::Types(types) = gives.what.filter {
            types.0
        } else if matches!(gives.what.filter, Filter::Not(&Filter::Types(Types::LAND))) {
            u16::MAX
        } else {
            u16::MAX - 1
        };
        Prompt::new(Purpose::Sacrifice).count(kind)
    };
    let most = if done {
        u16::try_from(s.each_token(left).count()).unwrap_or(u16::MAX)
    } else {
        1
    };
    Ok(Decision::options(
        c.player,
        DecisionKind::ChooseUpTo,
        list,
        prompt.most(most),
    ))
}

/// Why `player` can't cast the card in `slot`, whose caster may give up any number of objects,
/// if they can't: giving up every one that keeps its mana, and then the rest one after another,
/// never leaves the cost payable. `tries` is as for [`refusal`].
#[cold]
#[inline(never)]
pub(in crate::casting) fn giving_refusal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    gives: Gives,
    tries: impl Fn(Less, Bitboard<L::Slot>) -> Option<Refusal<L>>,
) -> Option<Refusal<L>> {
    // The parts of the cost are checked apart, so where they can't be paid the refusal is theirs.
    let all = (gives.most(s, t, player, slot)).unwrap_or(Bitboard::EMPTY);
    let with = |chosen: Bitboard<L::Slot>| {
        tries(
            Less::generic(u64::from(gives.what.less).saturating_mul(s.each_token(chosen).count())),
            gives.held(s, t, player, chosen),
        )
    };
    let spend = gives.spendable(s, t, player, all);
    let mut set = all & !spend;
    let mut refused = with(set)?;
    for slot in gives.cheapest_first(s, t, spend) {
        set.insert(slot);
        refused = with(set)?;
    }
    Some(refused)
}
