//! What an ability reads of what a cost took other than the object itself: how many objects, the
//! total power of the creatures a spell's additional cost sacrificed, the total mana value of the
//! cards it discarded, or what kind of object it was.
//!
//! Implements: none. Checks whether the engine supports the costs in a card definition.

use super::paid_object::names_only_how_many;
use vellum_card::{
    Ability, AbilityKind, Amount, Chosen, Condition, CostAction, CostPart, Face, Filter, Measure,
    Node, Objects, PaidAmount, Quality, StatValue,
};

/// How many times `a` reads how many objects a cost took.
pub(super) fn counts_paid(a: &Ability) -> usize {
    let mut counts = 0;
    a.walk(&mut |node| {
        if let Node::Amount(Amount::Count(Objects::Paid(_))) = node {
            counts += 1;
        }
    });
    counts
}

/// Whether `a` asks what its cost unattached an Equipment from
/// ([`Condition::UnattachedFrom`]) where the engine does not keep the answer: the answer takes the
/// place of X on the stack entry, so the cost unattaches, nothing else puts a number there (an
/// announced X, what a cost took, the mana spent), the ability reads no X, and every question
/// names one filter.
pub(super) fn loses_unattached_from(a: &Ability) -> bool {
    let (mut asked, mut differs, mut reads_x) = (None, false, false);
    a.walk(&mut |node| {
        if let Node::Condition(&Condition::UnattachedFrom(filter)) = node {
            differs |= asked.replace(filter).is_some_and(|other| other != filter);
        }
        reads_x |= matches!(
            node,
            Node::Amount(Amount::X | Amount::Paid(PaidAmount::TotalPowerPaid))
        );
    });
    if asked.is_none() {
        return false;
    }
    let cost = a.cost();
    let counts = |part: &CostPart| {
        matches!(
            part,
            CostPart::This(
                CostAction::RevealChoice
                    | CostAction::RevealChosenOpponent
                    | CostAction::RemoveCounters(..)
            ) | CostPart::Granter(CostAction::RemoveCounters(..))
        ) || matches!(part, CostPart::Chosen(_, chosen)
            if matches!(chosen.measure, Measure::AtLeast(_)))
    };
    differs
        || reads_x
        || !a.cost_unattaches()
        || cost.announces_x()
        || a.takes_x_from_cost()
        || a.reads_activation_mana()
        || cost.parts().iter().any(counts)
}

/// Whether every reference of `a` to what a cost took asks what kind of object it was
/// ([`Condition::Is`]), "If the discarded card was a Zombie card", or its mana value
/// ([`Amount::ManaValue`]), "damage equal to the discarded card's mana value", or whether it had a
/// nonbasic land type ([`Condition::ReturnedLandHadNonbasicType`]). All are read from what was kept
/// of the object as it left.
pub(super) fn asks_only_what_it_was(a: &Ability) -> bool {
    let (mut references, mut answered) = (0usize, 0usize);
    a.walk(&mut |node| {
        references += usize::from(matches!(node, Node::Objects(Objects::Paid(_))));
        answered += usize::from(matches!(
            node,
            Node::Condition(
                Condition::Is(Objects::Paid(_), _) | Condition::ReturnedLandHadNonbasicType
            ) | Node::Amount(Amount::ManaValue(Objects::Paid(_)))
        ));
    });
    references == answered
}

/// Whether `a` reads the total power of what a cost sacrificed ([`PaidAmount::TotalPowerPaid`]), which
/// a spell keeps ([`keeps`]) and an ability that sacrifices its source with the others
/// ([`keeps_with_source`]).
pub(super) fn reads(a: &Ability) -> bool {
    let mut reads = false;
    a.walk(&mut |node| {
        reads |= matches!(node, Node::Amount(Amount::Paid(PaidAmount::TotalPowerPaid)));
    });
    reads
}

/// Whether the engine keeps what the activated ability `a` reads of the permanents its cost
/// sacrificed with its source, "sacrifice this artifact and any number of creatures you control"
/// ([`vellum_card::Cost::sacrifices_this_and_others`]): their total power, in the place of the stack
/// entry's X, and their cards in the graveyard, each linked to the source
/// ([`crate::Memo::SacrificedWith`]). The cost has no {X} of its own.
pub(super) fn keeps_with_source(a: &Ability) -> bool {
    let mut others = false;
    a.walk(&mut |node| {
        if let Node::Objects(Objects::Paid(action)) = node {
            others |= *action != CostAction::Sacrifice;
        }
        others |= matches!(
            node,
            Node::Amount(Amount::X | Amount::Count(Objects::Paid(_)))
        );
    });
    a.kind() == AbilityKind::Activated
        && a.cost().sacrifices_this_and_others()
        && !a.cost().announces_x()
        && !a.takes_x_from_cost()
        && reads(a)
        && !others
}

/// Whether the engine keeps what the spell ability `a` of `face` reads of what a cost took, where
/// that is the total power of the creatures sacrificed ([`PaidAmount::TotalPowerPaid`]): the one part
/// of the additional cost paid with objects sacrifices any number of permanents
/// ([`CostPart::sacrifice_any_number`]) or all of a kind ([`CostPart::sacrifice_all`]). The spell
/// keeps the total as its X, so no cost it may be
/// cast for has an {X} or sets one.
pub(super) fn keeps(face: &Face, a: &Ability) -> bool {
    let mut with_objects = (face.additional_cost.iter())
        .filter(|part| matches!(part, CostPart::Chosen(..) | CostPart::Choose(_)));
    let sacrifices_any_number = matches!(
        (with_objects.next(), with_objects.next()),
        (
            Some(CostPart::Chosen(
                CostAction::Sacrifice,
                Chosen {
                    measure: Measure::AtLeast(_) | Measure::All,
                    ..
                },
            )),
            None,
        )
    );
    let announces_x = face.cost.x > 0
        || face.casting.iter().any(|option| option.cost().x > 0)
        || (face.additional_cost.iter()).any(|part| {
            part.puts_x_counters() || matches!(part, CostPart::LifeX | CostPart::DiscardAtRandomX)
        });
    let mut others = false;
    a.walk(&mut |node| {
        others |= matches!(
            node,
            Node::Objects(Objects::Paid(_)) | Node::Amount(Amount::X)
        );
    });
    a.kind() == AbilityKind::Spell && sacrifices_any_number && !announces_x && !others
}

/// Whether `a` reads the X of its stack entry, or the total power that takes the place of one.
fn reads_x(a: &Ability) -> bool {
    let mut reads = false;
    a.walk(&mut |node| {
        reads |= matches!(
            node,
            Node::Amount(Amount::X | Amount::Paid(PaidAmount::TotalPowerPaid))
                | Node::Filter(Filter::Stat {
                    value: StatValue::X | StatValue::XPlus(_),
                    ..
                })
        );
    });
    reads
}

/// Whether the engine keeps each of the permanents that the cost of the activated ability `a`
/// taps, where that is a printed number of them, more than one, and every reference of `a` to them
/// asks for a creature type in common with each ([`Filter::SharesCreatureTypeWithObjects`]). The
/// stack entry keeps the number of their group in the place of its X
/// ([`crate::State::record_paid_group`]), so nothing else about the ability may use that place: its
/// cost has only mana with no {X}, {T} and {Q} beside them.
///
/// It keeps each card that a cost exiles by its mana symbols too ([`Measure::ManaSymbols`]), in
/// the same group, and then any reference may name them. And it keeps the permanents that a cost
/// sacrificed up to a number of ([`Measure::UpTo`]), where every reference counts the card types
/// among them.
pub(super) fn keeps_each_paid(a: &Ability) -> bool {
    let cost = a.cost();
    let exiled_chosen = cost.exiles_chosen();
    let mut others = cost.parts().iter().filter(|part| {
        !matches!(
            part,
            CostPart::This(CostAction::Tap | CostAction::Untap | CostAction::Sacrifice)
        )
    });
    let (Some(CostPart::Chosen(action, chosen)), None) = (others.next(), others.next()) else {
        return false;
    };
    let exiled = cost.exiles_by_symbols();
    let (mut references, mut answered, mut reads_exiled_for_cost) = (0usize, 0usize, false);
    a.walk(&mut |node| {
        references += usize::from(matches!(node, Node::Objects(Objects::Paid(_))));
        reads_exiled_for_cost |= matches!(node, Node::Objects(Objects::ExiledForThisCost));
        answered += usize::from(matches!(
            node,
            Node::Filter(Filter::SharesCreatureTypeWithObjects(Objects::Paid(
                CostAction::Tap
            ))) | Node::Amount(Amount::Distinct(
                Quality::CardType,
                Objects::Paid(CostAction::Sacrifice)
            ))
        ));
    });
    let exiled_for_cost =
        exiled_chosen && *action == CostAction::Exile && reads_exiled_for_cost && references == 0;
    let sacrificed = cost.sacrifices_up_to() && *action == CostAction::Sacrifice;
    if !exiled && !exiled_for_cost && !sacrificed && *action != CostAction::Tap {
        return false;
    }
    debug_assert!(!exiled || matches!(chosen.measure, Measure::ManaSymbols(..)));
    a.reads_each_paid()
        && (exiled || exiled_for_cost || references == answered)
        && !cost.announces_x()
        && !a.takes_x_from_cost()
        && !a.names_granter()
        && !a.reads_activation_mana()
        && !reads_x(a)
}

/// Whether the engine keeps what the spell ability `a` of `face` reads of the permanents its
/// additional cost tapped or sacrificed, where that cost takes any number of them
/// ([`CostPart::tap_any_number`], [`CostPart::sacrifice_any_number`]): how many
/// ([`Amount::Count`] of [`Objects::Paid`]) and nothing else. The spell keeps the number as its X,
/// so no cost it may be cast for has an {X} or sets one, and the ability reads no X.
pub(super) fn keeps_how_many(face: &Face, a: &Ability) -> bool {
    let mut with_objects = (face.additional_cost.iter())
        .filter(|part| matches!(part, CostPart::Chosen(..) | CostPart::Choose(_)));
    let (
        Some(CostPart::Chosen(
            action @ (CostAction::Tap | CostAction::Sacrifice),
            Chosen {
                measure: Measure::AtLeast(_),
                ..
            },
        )),
        None,
    ) = (with_objects.next(), with_objects.next())
    else {
        return false;
    };
    if a.kind() != AbilityKind::Spell {
        return false;
    }
    let announces_x = face.cost.x > 0
        || face.casting.iter().any(|option| option.cost().x > 0)
        || (face.additional_cost.iter()).any(|part| {
            part.puts_x_counters() || matches!(part, CostPart::LifeX | CostPart::DiscardAtRandomX)
        });
    !announces_x && !reads_x(a) && names_only_how_many(a, *action)
}

/// Whether the engine keeps what the spell ability `a` of `face` reads of the cards its additional
/// cost discards, where that cost is "discard X cards" ([`CostPart::discard_x`]): their total mana
/// value alone ([`Amount::ManaValue`] of [`Objects::Paid`]). X has chosen the number of targets
/// and of cards by the time the cards are discarded, and the total then takes its place on the
/// stack entry, so nothing the ability does afterwards may read X, and no other cost sets one.
pub(super) fn keeps_discarded(face: &Face, a: &Ability) -> bool {
    let discards_x = matches!(
        face.additional_cost,
        [CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                measure: Measure::ExactlyX,
                ..
            },
        )]
    );
    let announces_x = face.cost.x > 0 || face.casting.iter().any(|option| option.cost().x > 0);
    let (mut named, mut totals) = (0, 0);
    a.walk(&mut |node| {
        if let Node::Objects(Objects::Paid(_)) = node {
            named += 1;
        } else if let Node::Amount(Amount::ManaValue(Objects::Paid(CostAction::Discard))) = node {
            totals += 1;
        }
    });
    a.kind() == AbilityKind::Spell && discards_x && !announces_x && named == totals && !reads_x(a)
}

#[cfg(test)]
mod tests {
    use vellum_card::{
        Ability, Amount, CardDef, Cost, CostAction, CostPart, Effect, Face, Filter, ManaCost,
        Objects, PaidAmount, Players, SizedTokens, Zone,
    };

    use super::super::{Unpayable, ability};
    use super::{keeps_discarded, keeps_how_many};
    use vellum_card::effect::build::sequence;

    static TOKEN: CardDef = vellum_card::definition::card("Token", &[Face::EMPTY]);
    static SIZED: SizedTokens = SizedTokens {
        player: Players::You,
        token: &TOKEN,
        count: Amount::Fixed(1),
        size: Amount::Paid(PaidAmount::TotalPowerPaid),
    };
    static EFFECT: Effect = Effect::CreateSizedTokens(&SIZED);

    /// The size of a token is an operand of its own, which must be asked whether it reads what a
    /// cost took as any other amount is.
    #[test]
    fn a_token_sized_by_what_a_cost_took_needs_a_cost_that_keeps_it() {
        let made = Ability::spell().effect(&EFFECT);
        assert!(made.names_paid());
        assert_eq!(ability(&made), Err(Unpayable::Named));
    }

    /// "Discard X cards. You gain life equal to the total mana value of the discarded cards."
    const DISCARDS_X: Face = Face {
        additional_cost: &[CostPart::discard_x()],
        ..Face::EMPTY
    };
    const TOTAL: Amount = Amount::ManaValue(Objects::Paid(CostAction::Discard));

    fn gains(effect: &'static Effect) -> Ability {
        Ability::spell().effect(effect)
    }

    /// The total takes the place of X on the stack entry, so a spell that would still need its X
    /// is refused.
    #[test]
    fn a_spell_keeps_the_total_it_discarded_only_where_nothing_reads_x() {
        const GAINS_TOTAL: Effect = Effect::GainLife {
            player: Players::You,
            amount: TOTAL,
        };
        static TOTAL_ALONE: Effect = GAINS_TOTAL;
        static BESIDE_X: Effect = sequence(&[
            GAINS_TOTAL,
            Effect::GainLife {
                player: Players::You,
                amount: Amount::X,
            },
        ]);
        let with_x_in_mana = Face {
            cost: ManaCost {
                x: 1,
                ..ManaCost::NONE
            },
            ..DISCARDS_X
        };
        assert!(keeps_discarded(&DISCARDS_X, &gains(&TOTAL_ALONE)));
        assert!(!keeps_discarded(&DISCARDS_X, &gains(&BESIDE_X)));
        assert!(!keeps_discarded(&with_x_in_mana, &gains(&TOTAL_ALONE)));
        assert!(!keeps_discarded(&Face::EMPTY, &gains(&TOTAL_ALONE)));
    }

    /// "Tap any number of untapped creatures you control. You gain life equal to the number of
    /// creatures tapped this way." The number takes the place of X on the stack entry, so a spell
    /// that also reads an X, or what one of the creatures is, is refused.
    #[test]
    fn a_spell_keeps_how_many_it_tapped_only_where_nothing_reads_x() {
        const TAPS: Face = Face {
            additional_cost: &[CostPart::tap_any_number(Filter::Any)],
            ..Face::EMPTY
        };
        const TAPPED: Objects = Objects::Paid(CostAction::Tap);
        const COUNT: Amount = Amount::Count(&TAPPED);
        static COUNTS: Effect = Effect::GainLife {
            player: Players::You,
            amount: COUNT,
        };
        static BESIDE_X: Effect = Effect::GainLife {
            player: Players::You,
            amount: Amount::Sum(&COUNT, &Amount::X),
        };
        static POWER: Effect = Effect::GainLife {
            player: Players::You,
            amount: Amount::Power(TAPPED),
        };
        let with_x_in_mana = Face {
            cost: ManaCost {
                x: 1,
                ..ManaCost::NONE
            },
            ..TAPS
        };
        assert!(keeps_how_many(&TAPS, &gains(&COUNTS)));
        assert!(!keeps_how_many(&TAPS, &gains(&BESIDE_X)));
        assert!(!keeps_how_many(&TAPS, &gains(&POWER)));
        assert!(!keeps_how_many(&with_x_in_mana, &gains(&COUNTS)));
        assert!(!keeps_how_many(&DISCARDS_X, &gains(&COUNTS)));
    }

    /// "Sacrifice any number of Spirits ... for each Spirit sacrificed this way" counts only what was
    /// sacrificed, and not beside the total power, which would take the same place.
    #[test]
    fn a_spell_keeps_how_many_it_sacrificed() {
        const COUNT_TAPPED: Amount = Amount::Count(&Objects::Paid(CostAction::Tap));
        static COUNTS: Effect = Effect::GainLife {
            player: Players::You,
            amount: COUNT_TAPPED,
        };
        const SACRIFICES: Face = Face {
            additional_cost: &[CostPart::sacrifice_any_number(Filter::Any)],
            ..Face::EMPTY
        };
        static SACRIFICED: Effect = Effect::GainLife {
            player: Players::You,
            amount: Amount::Count(&Objects::Paid(CostAction::Sacrifice)),
        };
        static OF_BOTH: Effect = Effect::GainLife {
            player: Players::You,
            amount: Amount::Sum(
                &Amount::Count(&Objects::Paid(CostAction::Sacrifice)),
                &Amount::Paid(PaidAmount::TotalPowerPaid),
            ),
        };
        assert!(keeps_how_many(&SACRIFICES, &gains(&SACRIFICED)));
        assert!(!keeps_how_many(&SACRIFICES, &gains(&COUNTS)));
        assert!(!keeps_how_many(&SACRIFICES, &gains(&OF_BOTH)));
    }

    /// "Tap two untapped creatures: You gain 1 life for each creature that shares a creature type
    /// with each creature tapped this way" is kept. Their total power is not, and neither are the
    /// two of a cost whose X needs the same place.
    #[test]
    fn each_of_several_tapped_permanents_is_kept_for_a_shared_creature_type() {
        const TAPPED: Objects = Objects::Paid(CostAction::Tap);
        const SHARING: Amount = Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::SharesCreatureTypeWithObjects(&TAPPED),
        });
        const TAP_TWO: CostPart = CostPart::tap_n(Filter::Any, 2);
        const fn gains(amount: Amount) -> Effect {
            Effect::GainLife {
                player: Players::You,
                amount,
            }
        }
        const SHARED: Effect = gains(SHARING);
        const POWER: Effect = gains(Amount::Power(TAPPED));
        const X: ManaCost = ManaCost {
            x: 1,
            ..ManaCost::NONE
        };
        let two = Ability::activated(Cost::part(&TAP_TWO));
        assert_eq!(ability(&two.effect(&SHARED)), Ok(()));
        assert_eq!(ability(&two.effect(&POWER)), Err(Unpayable::Named));
        let with_x = Ability::activated(Cost::of(X, &[TAP_TWO]));
        assert_eq!(ability(&with_x.effect(&SHARED)), Err(Unpayable::Named));
    }
}
