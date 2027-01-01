//! What the engine keeps of the mana spent to activate an ability, how it pays a cost that untaps
//! chosen permanents, and when it pays one that puts its own permanent into a library.
//!
//! Implements: none. Checks whether the engine supports the costs in a card definition.

use vellum_card::cost::{Chosen, Measure};
use vellum_card::{Ability, AbilityKind, CostAction, CostPart, Filter, ManaCost, Zone, ZoneSet};

use super::Unpayable;

/// Whether the engine keeps what `a` reads of the mana spent to activate it, and pays the part of
/// its cost that untaps permanents.
pub(super) fn check(a: &Ability) -> Result<(), Unpayable> {
    if a.reads_activation_mana() && !keeps_mana(a) {
        return Err(Unpayable::Named);
    }
    if a.kind() == AbilityKind::Activated && a.counts_resolutions() && !keeps_resolutions(a) {
        return Err(Unpayable::Named);
    }
    if a.cost().is_paid_card_mana_cost() && !pays_for_paid_card(a) {
        return Err(Unpayable::Part(CostPart::PaidCardManaCost));
    }
    // The stack entry keeps the creature where it would keep an object that another part chose.
    if let Some(of) = a.cost().mana_cost_of()
        && (*of != vellum_card::Objects::AttachedTo
            || a.kind() != AbilityKind::Activated
            || !a.cost().mana.is_zero()
            || a.cost().parts().len() != 1)
    {
        return Err(Unpayable::Part(CostPart::ManaCostOf(of)));
    }
    if let Some(part) = refused_for_the_target(a) {
        return Err(Unpayable::Part(part));
    }
    if let Some(part) = refused_for_an_opponent(a) {
        return Err(Unpayable::Part(part));
    }
    if let Some(filter) = a.cost().unattach_from_source()
        && !pays_unattach_from_source(a)
    {
        return Err(Unpayable::Part(CostPart::UnattachFromSource(filter)));
    }
    // One restriction governs all the {X} symbols of an activation (see CR 107.3a).
    let mut restricted = false;
    for part in a.cost().parts() {
        // The cost of an activation is kept in bytes, with no room for so many hybrid symbols.
        if let CostPart::SpendOnlyOnXColors(_) = part {
            return Err(Unpayable::Part(*part));
        }
        if let CostPart::SpendOnlyOnX(_) = part {
            if restricted || !a.cost().has_x_symbol() || a.kind() != AbilityKind::Activated {
                return Err(Unpayable::Part(*part));
            }
            restricted = true;
        }
    }
    if a.spends_only_mana_of_chosen_color() && !pays_chosen_color(a) {
        return Err(Unpayable::Named);
    }
    if let Some(sides) = a.cost().rolls_die()
        && !keeps_roll(a)
    {
        return Err(Unpayable::Part(CostPart::RollDie(sides)));
    }
    one_exile_from_hand(a)?;
    graveyard_top_alone(a)?;
    one_untap(a)
}

/// Whether the engine keeps the result of the die that the cost of `a` rolls
/// ([`CostPart::RollDie`]). It takes the place of the stack entry's X, so nothing else may be kept
/// there: an announced X, an amount of life, the mana spent, or what the cost took.
fn keeps_roll(a: &Ability) -> bool {
    let rolls = |part: &&CostPart| matches!(part, CostPart::RollDie(_));
    a.kind() == AbilityKind::Activated
        && a.cost().parts().iter().filter(rolls).count() == 1
        && !a.cost().announces_x()
        && a.cost().life_for().is_none()
        && !a.takes_x_from_cost()
        && !a.reads_activation_mana()
        && !a.names_paid()
}

/// Whether the engine can hold the mana of `a` to the color chosen for its permanent
/// ([`Ability::spends_only_mana_of_chosen_color`]): an activated ability of a permanent, whose
/// generic mana is what the color is asked of. A symbol of another color could not be paid.
fn pays_chosen_color(a: &Ability) -> bool {
    let mana = a.cost().mana;
    a.kind() == AbilityKind::Activated
        && a.zones() == ZoneSet::BATTLEFIELD
        && mana
            == ManaCost {
                generic: mana.generic,
                ..ManaCost::NONE
            }
}

/// Whether the part of the cost of `a` that exiles cards from its player's hand, if it has one, is
/// the only part that takes cards from there: each part is asked for by itself, so two could count
/// on the same card.
fn one_exile_from_hand(a: &Ability) -> Result<(), Unpayable> {
    let of_hand = |part: &&CostPart| {
        matches!(part, CostPart::Chosen(_, chosen) if chosen.zone == Zone::Hand)
            || matches!(part, CostPart::DiscardHand | CostPart::OneOf(_))
    };
    let parts = a.cost().parts();
    let exiles = parts.iter().any(|part| {
        matches!(part, CostPart::Chosen(CostAction::Exile, chosen) if chosen.zone == Zone::Hand)
    });
    match parts.iter().filter(of_hand).nth(1) {
        Some(part) if exiles => Err(Unpayable::Part(*part)),
        _ => Ok(()),
    }
}

/// Whether the part of the cost of `a` that exiles the top cards of its player's graveyard, if it
/// has one, is the only part that takes cards from there, and names no color: each part is checked by
/// itself, so two could count on the same card, and with no text change of the ability in mind.
fn graveyard_top_alone(a: &Ability) -> Result<(), Unpayable> {
    let parts = a.cost().parts();
    let top = |part: &&CostPart| matches!(part, CostPart::ExileTopOfGraveyard { .. });
    match parts.iter().find(top) {
        Some(part)
            if parts
                .iter()
                .filter(|part| part.takes_from(Zone::Graveyard))
                .count()
                > 1
                || matches!(
                    part,
                    CostPart::ExileTopOfGraveyard {
                        filter: Filter::ColorWords(_),
                        ..
                    }
                ) =>
        {
            Err(Unpayable::Part(*part))
        }
        _ => Ok(()),
    }
}

/// Whether the cost of `a`, which asks for the mana cost of a card it exiles
/// ([`CostPart::PaidCardManaCost`]), exiles one card of the payer's graveyard and asks for no other
/// mana. The card is chosen before anything else about the ability, and its stack entry keeps it
/// where it would keep the permanent that granted the ability or an object that settles X.
fn pays_for_paid_card(a: &Ability) -> bool {
    let cost = a.cost();
    let beside = [CostPart::PaidCardManaCost, CostPart::TAP];
    let mut others = (cost.parts().iter()).filter(|part| !beside.contains(part));
    let one_card = matches!(
        others.next(),
        Some(CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone: Zone::Graveyard,
                measure: Measure::Count(1),
                ..
            }
        ))
    ) && others.next().is_none();
    one_card
        && a.kind() == AbilityKind::Activated
        && cost.mana == ManaCost::NONE
        && !a.takes_x_from_cost()
        && !a.names_granter()
}

/// The part of the cost of `a` that asks for mana by what `a` targets
/// ([`vellum_card::Cost::aimed_amounts`]), where the engine can't pay it. The mana is found once the
/// one target is chosen, so the ability is activated and takes exactly one target.
fn refused_for_the_target(a: &Ability) -> Option<CostPart> {
    if !a.cost().reads_target() {
        return None;
    }
    let one = a.kind() == AbilityKind::Activated
        && matches!(a.targets(), [spec] if spec.count == 1 && spec.required_at(0) == 1);
    let part = |part: &&CostPart| matches!(part, CostPart::GenericMana(_));
    (!one).then(|| a.cost().parts().iter().copied().find(|p| part(&p)))?
}

/// The part of the cost of `a` that asks for mana for a number of an opponent chosen as `a` is announced
/// ([`vellum_card::Players::ChosenForCost`]), where the engine can't pay it. The stack entry keeps the
/// number as its X, so nothing else about the ability may use that place, and the opponent is chosen
/// where a card, a permanent or an X of another cost would be.
fn refused_for_an_opponent(a: &Ability) -> Option<CostPart> {
    let cost = a.cost();
    if !cost.names_chosen_opponent() {
        return None;
    }
    let paid = a.kind() == AbilityKind::Activated
        && !cost.announces_x()
        && !cost.chooses()
        && !cost.is_paid_card_mana_cost()
        && cost.life_for().is_none()
        && cost.unattach_from_source().is_none()
        && !a.takes_x_from_cost()
        && !a.reads_activation_mana();
    let part = |part: &&CostPart| matches!(part, CostPart::GenericMana(_));
    (!paid).then(|| cost.parts().iter().copied().find(|p| part(&p)))?
}

/// Whether the engine can pay [`CostPart::UnattachFromSource`] on `a`: an activated ability of a
/// permanent on the battlefield with at most one such part, and no other part that also keeps its
/// chosen object on the activation's stack entry.
fn pays_unattach_from_source(a: &Ability) -> bool {
    let count = a
        .cost()
        .parts()
        .iter()
        .filter(|part| matches!(part, CostPart::UnattachFromSource(_)))
        .count();
    count == 1
        && a.kind() == AbilityKind::Activated
        && a.zones() == ZoneSet::BATTLEFIELD
        && !a.cost().chooses()
        && !a.takes_x_from_cost()
        && !a.names_granter()
        && !a.cost().takes_granter()
        && !a.cost().is_paid_card_mana_cost()
}

/// Whether the engine keeps the mana spent to activate `a` for its effect to read
/// ([`vellum_card::PaidAmount::ActivationColorsSpent`],
/// [`vellum_card::PaidAmount::ActivationManaFrom`],
/// [`vellum_card::Condition::ActivationSpentFrom`]). The ability's stack entry keeps it where it
/// would keep the ability's X ([`crate::state::StackEntry::activation_spent`]), so nothing else
/// about the ability may use that place, and it reads only one of the colors, what made the mana
/// and the types it notes ([`vellum_card::KeywordEffect::NoteManaSpent`]).
fn keeps_mana(a: &Ability) -> bool {
    let (mut sources, mut one_source) = (None, true);
    a.activation_sources(&mut |from| one_source &= *sources.get_or_insert(from) == from);
    // A count takes the whole place, so it is of one subtype and no condition reads it as marks.
    if a.counts_activation_mana() && !(one_source && a.asks_no_activation_source()) {
        return false;
    }
    if cost_uses_x(a) {
        return false;
    }
    let reads = [
        sources.is_some(),
        a.reads_activation_colors(),
        a.notes_activation_mana(),
    ];
    a.kind() == AbilityKind::Activated && reads.into_iter().filter(|&reads| reads).count() <= 1
}

/// Whether the cost of `a` keeps a number where its stack entry keeps an X: an X it announces or
/// takes from a chosen object, or a number that one of its parts puts there.
fn cost_uses_x(a: &Ability) -> bool {
    let uses_x = |part: &CostPart| {
        matches!(
            part,
            CostPart::This(
                CostAction::RevealChoice
                    | CostAction::RevealChosenOpponent
                    | CostAction::RemoveCounters(..)
            )
        ) || matches!(part, CostPart::Chosen(_, chosen)
            if matches!(chosen.measure, Measure::AtLeast(_)))
    };
    a.cost().announces_x() || a.takes_x_from_cost() || a.cost().parts().iter().any(uses_x)
}

/// Whether the stack entry of the activated ability `a` has room for how many times `a` has
/// resolved this turn ([`vellum_card::Amount::TimesResolvedThisTurn`]), which it keeps in the place
/// of an X ([`crate::State::carry_resolutions`]).
fn keeps_resolutions(a: &Ability) -> bool {
    let parts = a.cost().parts();
    // How many objects "up to" took is kept there too, and so are life worked out as the ability
    // is activated and the result of a die.
    let counted = |part: &CostPart| {
        matches!(part, CostPart::LifeFor(_) | CostPart::RollDie(_))
            || matches!(part, CostPart::Chosen(_, chosen)
                if matches!(chosen.measure, Measure::UpTo(_)))
    };
    !cost_uses_x(a)
        && !a.reads_activation_mana()
        && !a.reads_each_paid()
        && a.unattached_from().is_none()
        && !parts.iter().any(counted)
}

/// Whether the part of the cost of `a` that untaps chosen permanents, if it has one, is the only
/// part paid with chosen objects. {T} and {Q} are about the permanent with the ability. The permanents it takes may be tapped for mana first, so whether
/// it can be paid is asked after the mana, of that part alone.
fn one_untap(a: &Ability) -> Result<(), Unpayable> {
    let cost = a.cost();
    if cost.chosen_untap().is_none() {
        return Ok(());
    }
    let mut chosen = cost.parts().iter().filter(|part| {
        matches!(
            part,
            CostPart::Chosen(..)
                | CostPart::Materials(_)
                | CostPart::OneOf(_)
                | CostPart::Choose(_)
                | CostPart::Behold(_)
                | CostPart::BeholdAndExile(_)
                | CostPart::BeholdMany { .. }
                | CostPart::Granter(_)
                | CostPart::UnattachFromSource(_)
        ) || matches!(part, CostPart::This(action)
            if !matches!(action, CostAction::Tap | CostAction::Untap))
    });
    match chosen.nth(1) {
        Some(part) => Err(Unpayable::Part(*part)),
        None => Ok(()),
    }
}

/// "Equip—Pay 1 life for each card in your hand" and "{B}{B}, Pay half your life, rounded up": life
/// for an amount, alone or with mana, which the steps of an activation keep as they do an X. So the
/// mana has no {X} of its own. It has no Phyrexian symbol either: the life is worked out before the
/// ones paid with life are chosen.
pub(super) fn is_life_for_amount(a: &Ability) -> bool {
    a.kind() == vellum_card::AbilityKind::Activated
        && a.cost().life_for().is_some()
        && a.cost().mana.x == 0
        && a.cost().mana.phyrexian() == 0
}

/// Whether `part` of the cost of `a` is "Put this creature on the bottom of its owner's library",
/// of a permanent, or "Put this card from your graveyard on the bottom of your library". Nothing
/// else in the cost is chosen, which could take the permanent or the card first.
pub(super) fn bottoms_itself(a: &Ability, part: &CostPart) -> bool {
    *part == CostPart::BOTTOM
        && matches!(a.zones(), ZoneSet::BATTLEFIELD | ZoneSet::GRAVEYARD)
        && !a.cost().may_choose()
}

/// Whether `part` of the cost of `a` is "Unattach this Equipment", of a permanent on the
/// battlefield (see CR 701.3d).
pub(super) fn unattaches_itself(a: &Ability, part: &CostPart) -> bool {
    *part == CostPart::This(CostAction::Unattach) && a.zones() == ZoneSet::BATTLEFIELD
}

/// Whether the engine keeps the one object that a cost does `action` to, wherever it was: a sacrificed
/// permanent keeps its last-known information, a tapped one stays where it was, and a card put from
/// exile into a graveyard is recorded there.
pub(super) const fn keeps_one(action: CostAction) -> bool {
    matches!(
        action,
        CostAction::Sacrifice
            | CostAction::Tap
            | CostAction::PutExiledWithThis
            | CostAction::Unattach
    )
}

/// Whether only an activated ability's cost may have `part`: "Tap two untapped creatures you control
/// that share a creature type", "Reveal X red cards from your hand" and "Put a card exiled with this
/// creature into its owner's graveyard".
pub(super) const fn only_activations_pay(part: &CostPart) -> bool {
    part.reveals_x()
        || part.puts_exiled_with_this()
        || matches!(
            part,
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    measure: Measure::SharedCreatureType(2),
                    ..
                },
            )
        )
}

#[cfg(test)]
mod tests {
    use vellum_card::{Amount, Cost, Effect, Filter, Objects, Players, Types, mana};

    use super::*;

    const HALF: CostPart = CostPart::LifeFor(&Amount::Half {
        of: &Amount::Life(Players::You),
        round_up: true,
    });

    fn pays(cost: Cost) -> bool {
        super::super::ability(&Ability::activated(cost)).is_ok()
    }

    #[test]
    fn life_for_an_amount_is_paid_beside_mana_without_an_x_or_a_phyrexian_symbol() {
        assert!(pays(Cost::of(mana("{B}{B}"), &[HALF])));
        assert!(!pays(Cost::of(mana("{X}{B}"), &[HALF])));
        assert!(!pays(Cost::of(mana("{B/P}"), &[HALF])));
    }

    #[test]
    fn a_die_rolled_as_a_cost_keeps_the_only_x_of_an_activation() {
        const ROLL: CostPart = CostPart::RollDie(8);
        assert!(pays(Cost::of(mana("{6}"), &[ROLL])));
        assert!(!pays(Cost::of(mana("{X}"), &[ROLL])));
        assert!(!pays(Cost::of(mana("{6}"), &[ROLL, ROLL])));
        assert!(!pays(Cost::of(mana("{6}"), &[HALF, ROLL])));
        assert!(!pays(Cost::of(mana("{6}"), &[CostPart::RollDie(1)])));
        assert!(!super::super::supported::supports(
            &ROLL,
            super::super::supported::CostContext::Spell
        ));
    }

    #[test]
    fn only_an_activation_reveals_x_cards_or_takes_a_card_exiled_with_its_source() {
        for part in [
            CostPart::reveal_x(Filter::Any),
            CostPart::exiled_with_this_to_graveyard(),
        ] {
            assert!(super::super::supported::supports(
                &part,
                super::super::supported::CostContext::Activation
            ));
            assert!(!super::super::supported::supports(
                &part,
                super::super::supported::CostContext::Spell
            ));
        }
        let paid = Objects::Paid(CostAction::PutExiledWithThis);
        assert!(paid.names_paid() && keeps_one(CostAction::PutExiledWithThis));
    }

    /// An activated ability keeps how many times it has resolved this turn where its stack entry
    /// keeps an X, so its cost may put no number of its own there.
    #[test]
    fn an_ability_that_counts_its_resolutions_has_no_x() {
        const ONE_OR_MORE: Cost = Cost::of_parts(&[CostPart::sacrifice_at_least(
            Filter::Types(Types::CREATURE),
            1,
        )]);
        const ROLL: Cost = Cost::of_parts(&[CostPart::RollDie(8)]);
        static COUNTS: Effect = Effect::GainLife {
            player: Players::You,
            amount: Amount::TimesResolvedThisTurn,
        };
        let of = |cost| check(&Ability::activated(cost).effect(&COUNTS));
        assert_eq!(of(Cost::mana(mana("{2}"))), Ok(()));
        assert_eq!(of(Cost::mana(mana("{X}"))), Err(Unpayable::Named));
        assert_eq!(of(ONE_OR_MORE), Err(Unpayable::Named));
        assert_eq!(of(ROLL), Err(Unpayable::Named));
    }
}
