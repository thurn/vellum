//! The mana of an ability whose instructions add it ([`Ability::is_effect_mana`]), and what the
//! effects that change a tap for mana make of it.
//!
//! Implements: none. Resolves the products of the mana abilities that `mana::pay` implements.

use super::*;

/// Carries out the instructions of the mana ability `printed`, then changes the mana they added
/// as `changes` says. Which mana that is shows only once it is in the pool, so a replaced or
/// multiplied amount is taken out again and added anew.
///
/// Its player "adds mana" as it resolves, which is when the replacements and the additions apply
/// (see [CR 106.12a](https://yawgatog.com/resources/magic-rules/#R10612a): "An ability that
/// triggers 'whenever a permanent is tapped for mana' or is tapped for mana of a specified type
/// triggers whenever such a mana ability resolves and produces mana", and see
/// [CR 106.12b](https://yawgatog.com/resources/magic-rules/#R10612b): such an effect modifies
/// "the mana production event while such an ability is resolving").
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn activate<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (source, player, slot): (ObjectRef<L>, Seat, L::Slot),
    activation: PendingTrigger<L>,
    printed: &'static Ability,
    words: vellum_card::Words,
    restricted: Option<RememberedMana<L>>,
    tapped: bool,
    changes: MatchingChanges<L::Slot>,
    watched: Option<Box<resolved::Resolving<L>>>,
) -> Result<(), Full> {
    let crate::card::Behavior::Data(effect) = printed.body() else {
        return Ok(());
    };
    let before = s.player(player).mana();
    crate::interpret::run_effect_mana(s, t, sink, activation, printed, words, effect)?;
    let mut made = [(ManaColor::Colorless, 0); 6];
    let (mut total, mut kinds) = (0u64, 0u8);
    let now = s.player(player).mana().amounts();
    for ((made, color), (now, had)) in made
        .iter_mut()
        .zip(ManaColor::ALL)
        .zip(now.into_iter().zip(before.amounts()))
    {
        let added = now.to_u64().saturating_sub(had.to_u64());
        if added > 0 {
            *made = (color, added);
            total = total.checked_add(added).ok_or(Full::here())?;
            kinds |= 1 << color.index();
        }
    }
    if total == 0 {
        return match watched {
            Some(watched) => watched.finish_with_total(s, t, sink, source, 0, 0),
            None => Ok(()),
        };
    }
    let product = if changes.can_replace() {
        changes.choose(s, t, sink, (player, slot), (total, kinds))?
    } else {
        changes::Product {
            mana: None,
            multiplier: changes.multiplier,
            recolored: 0,
        }
    };
    let unchanged = product.mana.is_none() && product.multiplier == 1 && product.recolored == 0;
    // One replaced as a whole is of one kind by now.
    let replaced = product
        .mana
        .map(|mana| (ManaColor::ALL[lowest_kind(mana.colors)], mana.amount));
    if let Some(watched) = watched {
        let (total, kinds) = match product.mana {
            Some(mana) => (mana.amount, mana.colors),
            None => (total, product.own_kinds(kinds)),
        };
        let total = total.checked_mul(product.multiplier).ok_or(Full::here())?;
        watched.begin_product(s, t, sink, source, total, kinds)?;
    }
    if unchanged {
        super::super::borrowed::restrict_since(s, (source, player), before, restricted)?;
        let marks = remembered::marks_of(s, t, source);
        let mut production = production_of(&changes, 1, words, tapped, (restricted, marks))?;
        production.produced = kinds;
        return finish_product(s, t, sink, source, player, production);
    }
    for (color, added) in made {
        if added > 0 {
            let amount = L::Mana::try_from_u64(added).ok_or(Full::here())?;
            s.spend_mana(player, color, amount);
        }
    }
    if let Some((color, amount)) = replaced {
        made = [(ManaColor::Colorless, 0); 6];
        made[0] = (color, amount);
    } else {
        for (color, added) in &mut made {
            if *added > 0 {
                let kind = product.own_kinds(1 << color.index());
                *color = ManaColor::ALL[lowest_kind(kind)];
            }
        }
    }
    add_fixed(
        s,
        t,
        sink,
        (source, player),
        &made,
        restricted,
        words,
        tapped,
        (changes, product),
    )
}

/// What is left to do once an ability's own mana is added: the mana that `changes` adds.
pub(super) fn production_of<L: Layout>(
    changes: &MatchingChanges<L::Slot>,
    multiplier: u64,
    words: vellum_card::Words,
    tapped: bool,
    (restricted, marks): (Option<RememberedMana<L>>, u8),
) -> Result<ManaProduction<L>, Full> {
    let mana = |n: u64| L::Mana::try_from_u64(n).ok_or(Full::here());
    let each = |all: [u64; 6]| -> Result<[L::Mana; 6], Full> {
        let mut out = [L::Mana::ZERO; 6];
        for (dst, n) in out.iter_mut().zip(all) {
            *dst = mana(n)?;
        }
        Ok(out)
    };
    Ok(ManaProduction {
        words,
        exiled_colors: 0,
        terms: &[],
        multiplier: mana(multiplier)?,
        fixed: each(changes.fixed)?,
        type_produced: mana(changes.type_produced)?,
        if_produced: each(changes.if_produced)?,
        added_as: changes::added_as::<L>(changes.added_as)?,
        any_color: mana(changes.any_color)?,
        produced: 0,
        tapped,
        restricted,
        marks,
        x: 0,
        recolored: 0,
    })
}
