//! Neighbours of [`Modification`]s in continuous effects.

use vellum_card::{
    Amount, ChosenKind, Colors, CounterKind, Duration, EntryAction, FlashbackCost, Keywords, Lends,
    Lent, LentFrom, ManaCost, Modification, Replacement, Rewrite, Zone,
};

use super::super::{Kind, Neighbours, costs, here, leak, operands, targets};

#[allow(clippy::too_many_lines, reason = "one arm per modification")]
pub(super) fn modifications_of(modification: Modification) -> Neighbours<Modification> {
    use Modification as M;
    let mut out = Vec::new();
    let mut add = |m| out.push((format!("{m:?}"), m));
    match modification {
        M::AddTypes(types) | M::RemoveTypes(types) => add(M::SetTypes(types)),
        M::SetTypes(types) => add(M::AddTypes(types)),
        M::RemoveSubtype(subtype) => add(M::AddSubtype(subtype)),
        M::RemoveSupertypes(set) => add(M::AddSupertypes(set)),
        M::AddSubtypeWord(word) => add(M::SetSubtypeWord(word)),
        M::SetSubtypeWord(word) => add(M::AddSubtypeWord(word)),
        M::AddColorWords(words) => add(M::SetColorWords(words)),
        M::SetColorWords(words) => add(M::AddColorWords(words)),
        M::Chosen {
            kind: kind @ (ChosenKind::Color | ChosenKind::BasicLandType | ChosenKind::CreatureType),
            set,
        } => add(M::Chosen { kind, set: !set }),
        // A loss beside a "can't have" of the same keywords does nothing, so only this one moves.
        M::CantHaveKeywords(keywords) => add(M::LoseKeywords(keywords)),
        M::LoseProtection => add(M::LoseWard),
        M::LoseWard => add(M::LoseProtection),
        M::LoseLandwalk => add(M::LoseKeywords(Keywords::ANY_LANDWALK)),
        // Plain banding too.
        M::LoseBandsWithOther => add(M::LoseKeywords(Keywords::BANDING)),
        M::LoseProtectionFrom(words) => {
            let colors = words.read(&vellum_card::Words::NONE);
            add(M::lose_protection_from(if colors == Colors::WHITE {
                Colors::BLACK
            } else {
                Colors::WHITE
            }));
        }
        M::ModifyPt(p, t) => {
            for p in costs::signed(p) {
                add(M::ModifyPt(p, t));
            }
            for t in costs::signed(t) {
                add(M::ModifyPt(p, t));
            }
        }
        // One more or less than 9999 looks the same on any battlefield a scenario sets up.
        M::ModifyPtLarge(p, t) => {
            add(M::ModifyPtLarge(-p, -t));
            add(M::ModifyPtLarge(t, p));
        }
        M::MultiplyPt { .. } => multiplied(modification, &mut add),
        M::DefinePt { power, toughness } => defined(power, toughness, &mut add),
        M::SetBasePt(p, t) => {
            for (_, p) in operands::amounts(*p) {
                add(M::SetBasePt(leak(p), t));
            }
            for (_, t) in operands::amounts(*t) {
                add(M::SetBasePt(p, leak(t)));
            }
        }
        M::SetBasePower(p) => {
            for (_, p) in operands::amounts(*p) {
                add(M::SetBasePower(leak(p)));
            }
        }
        M::SetBaseToughness(t) => {
            for (_, t) in operands::amounts(*t) {
                add(M::SetBaseToughness(leak(t)));
            }
        }
        M::ControlBy(player) => {
            for (_, player) in operands::players(*player) {
                add(M::ControlBy(leak(player)));
            }
        }
        M::AddProtection(from) => {
            for from in super::protections::other_qualities(from) {
                add(M::AddProtection(from));
            }
        }
        M::HexproofFromOwnColors => add(M::AddKeywords(Keywords::HEXPROOF)),
        M::GrantDredge(n) => {
            for n in super::super::costs::unsigned(n) {
                add(M::GrantDredge(n));
            }
        }
        M::GrantBeamMeUp { exclude_source } => {
            add(M::GrantBeamMeUp {
                exclude_source: !exclude_source,
            });
        }
        M::GrantMiracle(cost) => add(M::GrantMiracle(ManaCost {
            generic: cost.generic + 1,
            ..cost
        })),
        M::GrantMiracleReduced(less) => {
            add(M::GrantMiracleReduced(less.saturating_sub(1)));
            add(M::GrantMiracleReduced(less.saturating_add(1)));
        }
        M::GrantFlashback { cost } => {
            let other = match cost {
                FlashbackCost::ItsManaCost => FlashbackCost::Generic(0),
                FlashbackCost::Generic(n) => FlashbackCost::Generic(n + 1),
                FlashbackCost::Mana(cost) => FlashbackCost::Mana(ManaCost {
                    generic: cost.generic + 1,
                    ..cost
                }),
            };
            add(M::GrantFlashback { cost: other });
        }
        // Without the triggered abilities.
        M::Lend(lent) if lent.which.triggered() => add(M::Lend(leak(Lent {
            which: Lends::Activated,
            ..*lent
        }))),
        // As often as their costs can be paid.
        M::Lend(lent) if lent.which.once_each_turn() => add(M::Lend(leak(Lent {
            which: Lends::Activated,
            ..*lent
        }))),
        // Permanents that a neighbouring filter accepts, and their mana abilities too.
        M::Lend(lent) if !lent.which.mana() => {
            add(M::Lend(leak(Lent {
                which: Lends::Activated,
                ..*lent
            })));
            if let LentFrom::Battlefield(filter) = lent.from {
                for (_, filter) in super::filters(filter) {
                    add(M::Lend(leak(Lent {
                        from: LentFrom::Battlefield(filter),
                        ..*lent
                    })));
                }
            }
        }
        // Permanents that a neighbouring filter accepts: with the lender's own name, say. Or
        // other cards on top of the library.
        M::Lend(lent) => {
            if let LentFrom::LibraryTop(filter) = lent.from {
                for (_, filter) in super::filters(filter) {
                    add(M::Lend(leak(Lent {
                        from: LentFrom::LibraryTop(filter),
                        ..*lent
                    })));
                }
            }
            if let LentFrom::Battlefield(filter) = lent.from {
                for (_, filter) in super::filters(filter) {
                    add(M::Lend(leak(Lent {
                        from: LentFrom::Battlefield(filter),
                        ..*lent
                    })));
                }
            }
        }
        M::BorrowProtection(from) => {
            if let LentFrom::ExiledWithThis(filter) = *from {
                for (_, filter) in super::filters(filter) {
                    add(M::BorrowProtection(leak(LentFrom::ExiledWithThis(filter))));
                }
            } else if let LentFrom::Graveyards(filter) = *from {
                for (_, filter) in super::filters(filter) {
                    add(M::BorrowProtection(leak(LentFrom::Graveyards(filter))));
                }
            } else if let LentFrom::Exile(filter) = *from {
                for (_, filter) in super::filters(filter) {
                    add(M::BorrowProtection(leak(LentFrom::Exile(filter))));
                }
            } else if let LentFrom::Battlefield(filter) = *from {
                for (_, filter) in super::filters(filter) {
                    add(M::BorrowProtection(leak(LentFrom::Battlefield(filter))));
                }
            }
        }
        M::BorrowKeywords { keywords, from } => {
            if let LentFrom::ExiledWithThis(filter) = *from {
                for (_, filter) in super::filters(filter) {
                    add(M::BorrowKeywords {
                        keywords,
                        from: leak(LentFrom::ExiledWithThis(filter)),
                    });
                }
            } else if let LentFrom::Graveyards(filter) = *from {
                for (_, filter) in super::filters(filter) {
                    add(M::BorrowKeywords {
                        keywords,
                        from: leak(LentFrom::Graveyards(filter)),
                    });
                }
            } else if let LentFrom::Exile(filter) = *from {
                for (_, filter) in super::filters(filter) {
                    add(M::BorrowKeywords {
                        keywords,
                        from: leak(LentFrom::Exile(filter)),
                    });
                }
            } else if let LentFrom::Battlefield(filter) = *from {
                for (_, filter) in super::filters(filter) {
                    add(M::BorrowKeywords {
                        keywords,
                        from: leak(LentFrom::Battlefield(filter)),
                    });
                }
            }
        }
        M::ModifyPtBy {
            power,
            toughness,
            signs,
        } => {
            for (_, p) in operands::amounts(*power) {
                add(M::ModifyPtBy {
                    power: leak(p),
                    toughness,
                    signs,
                });
            }
            for (_, t) in operands::amounts(*toughness) {
                add(M::ModifyPtBy {
                    power,
                    toughness: leak(t),
                    signs,
                });
            }
        }
        _ => {}
    }
    out
}

/// A [`Modification::DefinePt`] with a neighbour of its power or of its toughness.
fn defined(
    power: Option<&'static Amount>,
    toughness: Option<&'static Amount>,
    add: &mut impl FnMut(Modification),
) {
    use Modification as M;
    if let Some(p) = power {
        for (_, p) in operands::amounts(*p) {
            add(M::DefinePt {
                power: Some(leak(p)),
                toughness,
            });
        }
    }
    if let Some(t) = toughness {
        for (_, t) in operands::amounts(*t) {
            add(M::DefinePt {
                power,
                toughness: Some(leak(t)),
            });
        }
    }
}

/// A [`Modification::MultiplyPt`] by one more or less, or of the other of power and toughness.
fn multiplied(modification: Modification, add: &mut impl FnMut(Modification)) {
    use Modification as M;
    let M::MultiplyPt {
        factor,
        power,
        toughness,
    } = modification
    else {
        return;
    };
    for factor in costs::unsigned(factor).filter(|factor| matches!(factor, 2 | 3)) {
        add(M::MultiplyPt {
            factor,
            power,
            toughness,
        });
    }
    for (power, toughness) in [(!power, toughness), (power, !toughness)] {
        if power || toughness {
            add(M::MultiplyPt {
                factor,
                power,
                toughness,
            });
        }
    }
}

/// Neighbours of replacement rewrites that place or remove counters.
#[expect(
    clippy::too_many_lines,
    reason = "one arm for each rewrite that names a kind of counter"
)]
pub(super) fn counter_rewrites(
    replacement: &Replacement,
    out: &mut Vec<(&'static str, Kind, String, Replacement)>,
) {
    let mut push = |kind, name, rw| {
        out.push((
            "replacement rewrite",
            kind,
            name,
            Replacement {
                rewrite: rw,
                ..*replacement
            },
        ));
    };
    let mut change_kind = |kind, build: &dyn Fn(CounterKind) -> Rewrite| {
        for (name, other) in operands::counters(kind) {
            push(Kind::PlacedCounter, name, build(other));
        }
    };
    match replacement.rewrite {
        Rewrite::EntersWithCounters(kind, n) => {
            change_kind(kind, &|other| Rewrite::EntersWithCounters(other, n));
            // A fixed number is named by its value alone, as it was when the field was a number.
            let neighbours: Neighbours<Amount> = match *n {
                Amount::Fixed(n) => here(
                    "Amount",
                    &Amount::Fixed(n),
                    costs::unsigned(n)
                        .map(|n| (n.to_string(), Amount::Fixed(n)))
                        .collect(),
                ),
                // An entry replacement accepts a fixed count but no arithmetic expression.
                Amount::TimesKicked
                | Amount::SacrificedForSpell
                | Amount::NotedOnSpell(_)
                | Amount::ManaValue(_) => here(
                    "Amount",
                    n,
                    vec![("one counter".to_owned(), Amount::Fixed(1))],
                ),
                other => operands::amounts(other),
            };
            for (name, n) in neighbours {
                push(
                    Kind::ReplacementRewrite,
                    name,
                    Rewrite::EntersWithCounters(kind, leak(n)),
                );
            }
        }
        Rewrite::PreventAndAddCounters(kind) => change_kind(kind, &Rewrite::PreventAndAddCounters),
        Rewrite::PreventAndPutCounter(kind) => change_kind(kind, &Rewrite::PreventAndPutCounter),
        Rewrite::PreventAndAddCountersToDamaged(kind) => {
            change_kind(kind, &Rewrite::PreventAndAddCountersToDamaged);
        }
        Rewrite::AsCounters(kind) => change_kind(kind, &Rewrite::AsCounters),
        Rewrite::AsCountersOnThis(kind) => change_kind(kind, &Rewrite::AsCountersOnThis),
        Rewrite::CountersOnThisAndDamagedPlayerMills(kind) => {
            change_kind(kind, &Rewrite::CountersOnThisAndDamagedPlayerMills);
        }
        Rewrite::PreventAndRemoveOneCounter(kind) => {
            change_kind(kind, &Rewrite::PreventAndRemoveOneCounter);
        }
        Rewrite::PreventAlwaysAndRemoveOneCounter(kind) => {
            change_kind(kind, &Rewrite::PreventAlwaysAndRemoveOneCounter);
        }
        Rewrite::PreventAndRemoveCounters(kind, then) => {
            change_kind(kind, &|other| {
                Rewrite::PreventAndRemoveCounters(other, then)
            });
        }
        Rewrite::PreventAndRemoveUpTo(kind) => {
            change_kind(kind, &Rewrite::PreventAndRemoveUpTo);
        }
        Rewrite::PreventRemoveAndCreateTokens(kind, token) => {
            change_kind(kind, &|kind| {
                Rewrite::PreventRemoveAndCreateTokens(kind, token)
            });
        }
        Rewrite::PreventRemoveAndDistribute { remove, give } => {
            change_kind(remove, &|remove| Rewrite::PreventRemoveAndDistribute {
                remove,
                give,
            });
            for (name, give) in operands::player_counters(give) {
                push(
                    Kind::PlacedCounter,
                    name,
                    Rewrite::PreventRemoveAndDistribute { remove, give },
                );
            }
        }
        Rewrite::RemoveCounterToUntap(kind) => change_kind(kind, &Rewrite::RemoveCounterToUntap),
        Rewrite::PutCounterOnControlled { among, kind } => {
            change_kind(kind, &|kind| Rewrite::PutCounterOnControlled {
                among,
                kind,
            });
        }
        Rewrite::MayAddCounter { kind, otherwise } => {
            change_kind(kind, &|kind| Rewrite::MayAddCounter { kind, otherwise });
        }
        Rewrite::RevealOrControlCounter {
            filter,
            kind,
            count,
        } => change_kind(kind, &|kind| Rewrite::RevealOrControlCounter {
            filter,
            kind,
            count,
        }),
        // `without_a_kind` records the kinds of this one.
        Rewrite::ForEach {
            action: EntryAction::DiscardForCounters(_),
            ..
        } => {}
        Rewrite::WithEachCounterKindOn(_) => push(
            Kind::ReplacementRewrite,
            "one +1/+1 counter".to_owned(),
            Rewrite::EntersWithCounters(CounterKind::PlusOne, &Amount::Fixed(1)),
        ),
        Rewrite::ForEach { .. } | Rewrite::Tribute(_) => {
            operands::fixed_counter(CounterKind::PlusOne);
        }
        Rewrite::Sunburst => {
            operands::fixed_counter(CounterKind::PlusOne);
            operands::fixed_counter(CounterKind::Charge);
        }
        _ => {}
    }
}

/// What a rewrite that has a permanent enter as a copy with counters whatever it copies lets it
/// copy, and the copy's exception.
fn copies_with_counters(
    rewrite: Rewrite,
) -> Option<(&'static vellum_card::Filter, Option<vellum_card::ExceptIx>)> {
    match rewrite {
        Rewrite::EnterAsCopyWithCounters { of, .. } => Some((of, None)),
        Rewrite::EnterAsCopyWithCopiedCounters { of, except } => Some((of, except)),
        _ => None,
    }
}

/// The neighbour of "you may exile two [cards] from graveyards. If you do, it enters as a copy of
/// one" ([`Rewrite::CopyOneExilePair`]): a copy of a card that stays, with no counters.
fn exiled_pair_rewrites(
    replacement: &Replacement,
    out: &mut Vec<(&'static str, Kind, String, Replacement)>,
) {
    if let Rewrite::CopyOneExilePair { filter } = replacement.rewrite {
        out.push((
            "replacement rewrite",
            Kind::ReplacementRewrite,
            "a copy of a card that stays, with no counters".to_owned(),
            Replacement::enter_as_copy_of_card(filter, None, None),
        ));
    }
}

/// Neighbours of a copy that gains a keyword the copied permanent lacks
/// ([`Rewrite::EnterAsCopyGaining`]): one that never gains it, and one that always does.
fn gaining_rewrites(
    replacement: &Replacement,
    out: &mut Vec<(&'static str, Kind, String, Replacement)>,
) {
    if let Rewrite::EnterAsCopyGaining { of, except, .. } = replacement.rewrite {
        for (name, except) in [
            ("an exact copy", None),
            ("the exception whatever it copies", Some(except)),
        ] {
            out.push((
                "replacement rewrite",
                Kind::ReplacementRewrite,
                name.to_owned(),
                Replacement::enter_as_copy(of, except),
            ));
        }
    }
    // The copy without its keywords, for one that gains some until end of turn.
    if let Rewrite::EnterAsCopyThenGain { of, .. } = replacement.rewrite {
        out.push((
            "replacement rewrite",
            Kind::ReplacementRewrite,
            "a copy that gains nothing".to_owned(),
            Replacement::enter_as_copy_of_card(of, None, None),
        ));
    }
}

/// Neighbours of "you may have this enter as a copy of [a filter] in [a zone], except [...].
/// When you do, [...]" ([`Rewrite::EnterAsCopy`]): an exact copy, no linked ability, one that
/// enters untapped for "enter tapped as a copy", and for a copy of a card, one of a permanent
/// instead. A copy that enters with a counter under a condition ([`Rewrite::EnterAsCopyWithCounter`])
/// is one with no counter, one that always has it, and one that has it when the condition fails.
/// One with a counted number of counters ([`Rewrite::EnterAsCopyWithCounters`]) or with those of
/// the permanent copied ([`Rewrite::EnterAsCopyWithCopiedCounters`]) is one with none.
pub(super) fn copy_rewrites(
    replacement: &Replacement,
    out: &mut Vec<(&'static str, Kind, String, Replacement)>,
) {
    exiled_pair_rewrites(replacement, out);
    gaining_rewrites(replacement, out);
    if let Some((of, except)) = copies_with_counters(replacement.rewrite) {
        out.push((
            "replacement rewrite",
            Kind::ReplacementRewrite,
            "a copy with no counters".to_owned(),
            Replacement::enter_as_copy(of, except),
        ));
    }
    if let Rewrite::EnterAsCopyWithCounter {
        of,
        counter,
        if_copied,
    } = replacement.rewrite
    {
        let mut push = |name: &str, replacement| {
            out.push((
                "replacement rewrite",
                Kind::ReplacementRewrite,
                name.to_owned(),
                replacement,
            ));
        };
        push("an exact copy", Replacement::enter_as_copy(of, None));
        push(
            "a counter whatever it copies",
            Replacement::enter_as_copy_with_counter(of, counter, &vellum_card::Filter::Any),
        );
        push(
            "a counter if the copied permanent fails the filter",
            Replacement::enter_as_copy_with_counter(
                of,
                counter,
                leak(vellum_card::Filter::Not(if_copied)),
            ),
        );
        return;
    }
    type_counter_rewrites(replacement, out);
    let Rewrite::EnterAsCopy {
        of,
        zone,
        tapped,
        except,
        when_you_do,
        duration,
        type_counters,
    } = replacement.rewrite
    else {
        return;
    };
    let build = |zone, tapped, except, when_you_do| Rewrite::EnterAsCopy {
        of,
        zone,
        tapped,
        except,
        when_you_do,
        duration,
        type_counters,
    };
    let mut push = |name: &str, rewrite| {
        out.push((
            "replacement rewrite",
            Kind::ReplacementRewrite,
            name.to_owned(),
            Replacement {
                rewrite,
                ..*replacement
            },
        ));
    };
    if except.is_some() {
        push("an exact copy", build(zone, tapped, None, when_you_do));
    }
    if when_you_do.is_some() {
        push("no linked ability", build(zone, tapped, except, None));
    }
    // "Enter tapped as a copy" and "enter as a copy" are one word apart.
    if tapped {
        push("untapped", build(zone, false, except, when_you_do));
    }
    if zone != Zone::Battlefield {
        push(
            "a permanent",
            build(Zone::Battlefield, tapped, except, when_you_do),
        );
    }
    if duration != Duration::Indefinite {
        let lasting = Rewrite::EnterAsCopy {
            of,
            zone,
            tapped,
            except,
            when_you_do,
            duration: Duration::Indefinite,
            type_counters,
        };
        push("a copy for as long as it stays", lasting);
    }
}

/// Neighbours of a copy that enters with a counter for each type it would have: the same copy
/// without one of the counters.
fn type_counter_rewrites(
    replacement: &Replacement,
    out: &mut Vec<(&'static str, Kind, String, Replacement)>,
) {
    let Rewrite::EnterAsCopy { type_counters, .. } = replacement.rewrite else {
        return;
    };
    for left_out in 0..type_counters.len() {
        let mut rest = type_counters.to_vec();
        rest.remove(left_out);
        let mut rewrite = replacement.rewrite;
        if let Rewrite::EnterAsCopy { type_counters, .. } = &mut rewrite {
            *type_counters = rest.leak();
        }
        out.push((
            "replacement rewrite",
            Kind::ReplacementRewrite,
            format!("no counter for type {left_out}"),
            Replacement {
                rewrite,
                ..*replacement
            },
        ));
    }
}

/// Neighbours of "it becomes your choice of [forms]" ([`Rewrite::EntersAsForm`]): the same choice
/// without one of the forms. Of a form that a coin decides ([`Rewrite::EntersAsFlippedForm`]): the
/// forms the other way round.
pub(super) fn form_rewrites(
    replacement: &Replacement,
    out: &mut Vec<(&'static str, Kind, String, Replacement)>,
) {
    if let Rewrite::EntersAsFlippedForm(&[heads, tails]) = replacement.rewrite {
        out.push((
            "replacement rewrite",
            Kind::ReplacementRewrite,
            "forms swapped".to_owned(),
            Replacement {
                rewrite: Rewrite::EntersAsFlippedForm(leak([tails, heads])),
                ..*replacement
            },
        ));
    }
    let Some(forms) = replacement.rewrite.forms().filter(|forms| forms.len() > 2) else {
        return;
    };
    for left_out in 0..forms.len() {
        let mut rest = forms.to_vec();
        rest.remove(left_out);
        out.push((
            "replacement rewrite",
            Kind::ReplacementRewrite,
            format!("no form {left_out}"),
            Replacement {
                rewrite: Rewrite::EntersAsForm(rest.leak()),
                ..*replacement
            },
        ));
    }
}

/// The neighbours of each change that [`Rewrite::EnterModified`] gives an entering permanent, and
/// the permanent entering without that change.
pub(super) fn entering_changes(
    replacement: &Replacement,
    out: &mut Vec<(&'static str, Kind, String, Replacement)>,
) {
    let Rewrite::EnterModified(changes) = replacement.rewrite else {
        return;
    };
    let mut push = |name: String, changes: Vec<Modification>| {
        out.push((
            "replacement rewrite",
            Kind::ReplacementRewrite,
            name,
            Replacement {
                rewrite: Rewrite::EnterModified(changes.leak()),
                ..*replacement
            },
        ));
    };
    for (i, &change) in changes.iter().enumerate() {
        if changes.len() > 1 {
            let mut rest = changes.to_vec();
            rest.remove(i);
            push(format!("without {change:?}"), rest);
        }
        for (name, other) in modifications_of(change) {
            let mut others = changes.to_vec();
            others[i] = other;
            push(name, others);
        }
    }
}

/// The top of the library, and exile, in place of the bottom of a library.
pub(super) fn bottomed(
    replacement: &Replacement,
    out: &mut Vec<(&'static str, Kind, String, Replacement)>,
) {
    if replacement.rewrite != Rewrite::RevealAndPutOnBottom {
        return;
    }
    for (name, zone) in [("on top", Zone::Library), ("into exile", Zone::Exile)] {
        out.push((
            "replacement rewrite",
            Kind::ReplacementRewrite,
            name.to_owned(),
            Replacement {
                rewrite: Rewrite::ToZone(zone),
                ..*replacement
            },
        ));
    }
}

/// The rewrite that is one word from a rewrite with no number: a second token of the same kind
/// for one more of another, a token added beside any token for one added beside tokens of a card
/// type, entering tapped for entering untapped, and damage prevented with
/// nothing milled or drawn for it.
pub(super) fn other_rewrites(
    replacement: &Replacement,
    out: &mut Vec<(&'static str, Kind, String, Replacement)>,
) {
    let (name, rewrite) = match replacement.rewrite {
        Rewrite::PlusToken(_) => ("one more of those tokens", Rewrite::Plus(1)),
        // Beside tokens of every kind.
        Rewrite::PlusTokenTo(_, token) => ("beside any token", Rewrite::PlusToken(token)),
        Rewrite::EntersUntapped => ("tapped", Rewrite::EntersTapped),
        Rewrite::EntersTappedAndAttacking => ("tapped but not attacking", Rewrite::EntersTapped),
        // With no choice, to the other end of the library.
        Rewrite::MayToLibraryTop => ("on the bottom", Rewrite::ToLibraryBottom),
        // The damage is gone, and nobody mills for it.
        Rewrite::PreventAndMill(_) | Rewrite::InsteadDamagedPlayerMills => {
            ("milling nothing", Rewrite::PreventAll)
        }
        // Nothing is put on the source.
        Rewrite::CountersOnThisAndDamagedPlayerMills(_) => {
            ("no counters", Rewrite::InsteadDamagedPlayerMills)
        }
        // As many cards as there was damage.
        Rewrite::PreventAndMillTimes { players, .. } => {
            ("milling that many", Rewrite::PreventAndMill(players))
        }
        // The first token alone to choose.
        Rewrite::MayCreateInstead(tokens @ [_, _, ..]) => (
            "one token to choose",
            Rewrite::MayCreateInstead(&tokens[..1]),
        ),
        Rewrite::PreventAndBothDrawHalf => ("drawing nothing", Rewrite::PreventAll),
        // Nobody is dealt it.
        Rewrite::DealtToItsController => ("dealt to nobody", Rewrite::PreventAll),
        Rewrite::PreventHalfRoundedUp => ("all of it", Rewrite::PreventAll),
        Rewrite::PreventAndExileTop | Rewrite::PreventAndExileFromGraveyard => {
            ("exiling nothing", Rewrite::PreventAll)
        }
        // The game goes on where the graveyard holds too few.
        Rewrite::ExileGraveyardOrLose => ("losing nothing", Rewrite::PreventAndExileFromGraveyard),
        Rewrite::GainNoLife | Rewrite::DrawInstead => {
            ("losing that much life", Rewrite::LoseThatMuchLife)
        }
        Rewrite::PreventAndGainLife => ("gaining nothing", Rewrite::PreventAll),
        Rewrite::PreventAndCreateTokens(_) => ("creating nothing", Rewrite::PreventAll),
        Rewrite::PreventAndShuffleIntoLibrary => ("shuffling nothing", Rewrite::PreventAll),
        Rewrite::PreventRemoveAndCreateTokens(kind, _) => {
            ("creating nothing", Rewrite::PreventAndRemoveUpTo(kind))
        }
        Rewrite::PreventRemoveAndDistribute { remove, .. } => (
            "giving no counters",
            Rewrite::PreventAndRemoveCounters(remove, None),
        ),
        Rewrite::ExileAndTakeTurn => ("no extra turn", Rewrite::ToZone(Zone::Exile)),
        Rewrite::HalveRoundedDown => ("twice as many", Rewrite::Multiply(2)),
        Rewrite::PreventAllBut(n) => (
            "one more damage left",
            Rewrite::PreventAllBut(n.saturating_add(1)),
        ),
        // The damage to the permanent is gone, and nobody draws or sacrifices for it.
        rewrite @ (Rewrite::PreventAndSourceControllerDraws
        | Rewrite::InsteadSacrificePermanents) => {
            let nothing = if rewrite == Rewrite::InsteadSacrificePermanents {
                "sacrificing nothing"
            } else {
                "drawing nothing"
            };
            out.push((
                "replacement rewrite",
                Kind::ReplacementRewrite,
                nothing.to_owned(),
                Replacement::prevents_damage_matching(&vellum_card::DamageMatch {
                    to: Some(vellum_card::Recipients::Permanents(
                        vellum_card::Objects::This,
                    )),
                    ..vellum_card::DamageMatch::ANY
                }),
            ));
            return;
        }
        _ => return,
    };
    out.push((
        "replacement rewrite",
        Kind::ReplacementRewrite,
        name.to_owned(),
        Replacement {
            rewrite,
            ..*replacement
        },
    ));
}

/// "Choose another [permanent] you control" and "put a counter on a [permanent] you control" of
/// each other kind of permanent ([`Rewrite::ChoosePermanent`],
/// [`Rewrite::PutCounterOnControlled`]), and the name of each other kind of revealed card
/// ([`Rewrite::NameFromHands`]).
pub(super) fn chosen_permanents(
    replacement: &Replacement,
    out: &mut Vec<(&'static str, Kind, String, Replacement)>,
) {
    let (among, rewrite): (_, &dyn Fn(&'static vellum_card::Filter) -> Rewrite) = match replacement
        .rewrite
    {
        Rewrite::ChoosePermanent { among, optional } => (among, &move |among| {
            Rewrite::ChoosePermanent { among, optional }
        }),
        Rewrite::EntersAttachedToChosen(among) => (among, &Rewrite::EntersAttachedToChosen),
        Rewrite::MayAttachTo(among) => (among, &Rewrite::MayAttachTo),
        Rewrite::PutCounterOnControlled { among, kind } => (among, &move |among| {
            Rewrite::PutCounterOnControlled { among, kind }
        }),
        Rewrite::FirstTokensAsChosenCopies(among) => (among, &Rewrite::FirstTokensAsChosenCopies),
        Rewrite::NameFromHands(players, among) => {
            (among, &move |among| Rewrite::NameFromHands(players, among))
        }
        _ => return,
    };
    let scope = if let Rewrite::NameFromHands(..) = replacement.rewrite {
        targets::Scope::Card
    } else {
        targets::Scope::Battlefield
    };
    let changed = targets::filters_in(*among, scope);
    out.extend(changed.into_iter().map(|(name, among)| {
        (
            "replacement rewrite",
            Kind::ReplacementRewrite,
            name,
            Replacement {
                rewrite: rewrite(leak(among)),
                ..*replacement
            },
        )
    }));
}
