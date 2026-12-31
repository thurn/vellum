//! Neighbours of the mana and nonmana parts of a cost.

use vellum_card::{Cost, CostAction, CostPart, Filter, ManaCost, Measure, Objects, Removed, Zone};

use super::{Kind, Neighbours, leak, leak_slice, noted, operands, targets};

pub(super) fn unsigned(n: u8) -> impl Iterator<Item = u8> {
    [n.checked_sub(1), n.checked_add(1)].into_iter().flatten()
}

pub(super) fn signed(n: i8) -> impl Iterator<Item = i8> {
    [n.checked_sub(1), n.checked_add(1)].into_iter().flatten()
}

pub(super) fn costs(
    cost: Cost,
    generic: bool,
    granted: bool,
    valid: impl Fn(Cost) -> bool,
) -> Vec<(Kind, String, Cost)> {
    let mut out = Vec::new();
    if generic {
        for value in unsigned(cost.mana.generic) {
            let mana = ManaCost {
                generic: value,
                ..cost.mana
            };
            out.push((
                Kind::ActivatedGeneric,
                format!("generic {value}"),
                Cost::of(mana, cost.parts()),
            ));
        }
    }
    let priced = (!generic).then(|| priced_tap(cost, &valid)).flatten();
    let parts = parts_where(
        cost.parts(),
        |parts| valid(Cost::of(cost.mana, parts)),
        priced.is_some(),
    );
    if granted || parts.is_empty() {
        out.extend(priced.map(|cost| (Kind::CostPart, "generic 1 added".to_owned(), cost)));
    }
    out.extend(
        parts
            .into_iter()
            .map(|(name, parts)| (Kind::CostPart, name, Cost::of(cost.mana, parts))),
    );
    out
}

/// "{1}, {T}" for a mana ability whose whole cost is {T}. For a granted ability, keep this
/// neighbour even when sacrificing the recipient is also supported. An exact-mana payment
/// distinguishes an added mana price from a change to what happens to the recipient.
fn priced_tap(cost: Cost, valid: impl Fn(Cost) -> bool) -> Option<Cost> {
    if !cost.mana.is_zero() || *cost.parts() != [CostPart::TAP] {
        return None;
    }
    let priced = Cost::of(ManaCost::generic(1), cost.parts());
    valid(priced).then_some(priced)
}

pub(super) fn parts(parts: &'static [CostPart]) -> Neighbours<&'static [CostPart]> {
    parts_where(parts, |_| true, false)
}

/// The neighbours of `parts` that `valid` accepts. `priced` says that the caller has a neighbour
/// of the whole cost for a part with none of its own ([`priced_tap`]).
fn parts_where(
    parts: &'static [CostPart],
    valid: impl Fn(&'static [CostPart]) -> bool,
    priced: bool,
) -> Neighbours<&'static [CostPart]> {
    let mut out = Vec::new();
    for (index, &part) in parts.iter().enumerate() {
        // Announcing the activation of a card in a hand reveals the card (CR 602.2a), so
        // "Reveal this card from your hand" changes nothing that a player could see.
        if part == CostPart::This(CostAction::Reveal) {
            operands::revealed_anyway(part);
            continue;
        }
        let before = out.len();
        let mut remaining = parts.to_vec();
        remaining.remove(index);
        let remaining = leak_slice(remaining);
        if valid(remaining) {
            out.push((format!("drop part {index}"), remaining));
        }
        for (name, changed) in changes(part) {
            let mut changed_parts = parts.to_vec();
            changed_parts[index] = changed;
            let changed_parts = leak_slice(changed_parts);
            if valid(changed_parts) {
                out.push((format!("part {index} {name}"), changed_parts));
            }
        }
        if out.len() == before {
            out.extend(untapping(part, parts, &valid).map(|cost| {
                let name = format!("part {index} untap");
                (name, cost)
            }));
        }
        noted(
            "CostPart",
            &part,
            (out.len() - before).max(usize::from(priced)),
        );
    }
    out
}

/// The cost with `{Q}` in place of the `{T}` that `part` is, for a `{T}` with no other legal
/// change. A mana ability that costs mana and sacrifices its source, such as "{1}, {T}, Sacrifice
/// this artifact: Add {G}", can't be paid with its `{T}` left out. One with `{Q}` can be paid only
/// when that is the whole of its other cost, so the sacrifice beside the `{T}` goes too.
fn untapping(
    part: CostPart,
    parts: &'static [CostPart],
    valid: impl Fn(&'static [CostPart]) -> bool,
) -> Option<&'static [CostPart]> {
    const UNTAP: &[CostPart] = &[CostPart::UNTAP];
    let only_source = parts.iter().all(|part| matches!(part, CostPart::This(_)));
    (part == CostPart::TAP && only_source && valid(UNTAP)).then_some(UNTAP)
}

/// Emerge and harmonize select one permanent or at most one, respectively.
/// The keyword determines the action and count. Only the filter varies.
pub(super) fn reduced_parts(cost: &'static [CostPart]) -> Neighbours<&'static [CostPart]> {
    let [part @ CostPart::Chosen(action, chosen)] = cost else {
        return parts(cost);
    };
    let changes = chosen_filters(*chosen, |chosen| CostPart::Chosen(*action, chosen));
    noted("CostPart", part, changes.len());
    changes
        .into_iter()
        .map(|(name, changed)| (format!("part 0 {name}"), leak_slice(vec![changed])))
        .collect()
}

/// A cost for an amount, for each neighbour of the amount.
fn for_amount(
    amount: vellum_card::Amount,
    build: fn(&'static vellum_card::Amount) -> CostPart,
) -> Neighbours<CostPart> {
    operands::amounts(amount)
        .into_iter()
        .map(|(name, amount)| (name, build(super::leak(amount))))
        .collect()
}

/// A payment of the payer's own counters: another number of them, or another amount.
fn own_counters(part: CostPart) -> Neighbours<CostPart> {
    if let CostPart::PayCounters(kind, n) = part {
        unsigned(n)
            .map(|n| (n.to_string(), CostPart::PayCounters(kind, n)))
            .collect()
    } else if let CostPart::PayCountersFor(kind, &amount) = part {
        operands::amounts(amount)
            .into_iter()
            .map(|(name, amount)| {
                let amount = super::leak(amount);
                (name, CostPart::PayCountersFor(kind, amount))
            })
            .collect()
    } else if let CostPart::PayCountersX(kind) = part {
        vec![("1 counter".to_owned(), CostPart::PayCounters(kind, 1))]
    } else {
        unreachable!("only a payment of the payer's own counters");
    }
}

/// A cost that removes X, any number or all of the counters of a kind: one of them alone, and all
/// of them for the first two. "Any number" says what X does, which only the effect's words tell
/// apart. "−X" as one loyalty counter, and as none. A number that the card prints or an effect
/// reads has none here.
fn counted_removal(part: CostPart) -> Neighbours<CostPart> {
    if let CostPart::This(CostAction::RemoveCounters(Some(kind), removed)) = part
        && !matches!(removed, Removed::Exactly(_) | Removed::For(_))
    {
        let mut out = vec![("1 counter".to_owned(), CostPart::remove(kind))];
        if removed != Removed::All {
            out.push(("all counters".to_owned(), CostPart::remove_all(kind)));
        }
        out
    } else if part == CostPart::LoyaltyX {
        [0, -1]
            .map(|n| (n.to_string(), CostPart::Loyalty(n)))
            .into()
    } else {
        Vec::new()
    }
}

#[allow(clippy::too_many_lines, reason = "one arm per kind of cost part")]
fn changes(part: CostPart) -> Neighbours<CostPart> {
    let number = |n, build: fn(u8) -> CostPart| {
        unsigned(n)
            .map(|value| (value.to_string(), build(value)))
            .collect()
    };
    match part {
        CostPart::This(CostAction::Tap | CostAction::ReturnToHand | CostAction::Bottom) => {
            vec![("sacrifice".to_owned(), CostPart::SACRIFICE)]
        }
        CostPart::This(CostAction::Sacrifice | CostAction::Untap) => {
            vec![("tap".to_owned(), CostPart::TAP)]
        }
        CostPart::Mill(n) => number(n, CostPart::Mill),
        CostPart::ExileTop(n) => (number(n, CostPart::ExileTop).into_iter())
            .chain([("mill".to_owned(), CostPart::Mill(n))])
            .collect(),
        CostPart::ExileTopOfGraveyard { count, filter } => graveyard_top(count, filter),
        CostPart::This(CostAction::PutCounters(kind, n)) => {
            put_counters(kind, n, true, |kind, n| {
                CostPart::This(CostAction::PutCounters(kind, n))
            })
        }
        // The things a cost does to the permanent that granted its ability.
        CostPart::Granter(CostAction::Exile) => {
            vec![("tap".to_owned(), CostPart::tap_granter())]
        }
        CostPart::Granter(CostAction::Unattach) => {
            vec![("sacrifice".to_owned(), CostPart::sacrifice_granter())]
        }
        CostPart::Granter(CostAction::Tap | CostAction::Sacrifice) => {
            vec![("exile".to_owned(), CostPart::exile_granter())]
        }
        CostPart::LoyaltyX | CostPart::This(CostAction::RemoveCounters(Some(_), _)) => {
            counted_removal(part)
        }
        CostPart::This(_)
        | CostPart::SpendOnlyOnXColors(_)
        | CostPart::SpendOnlyOnX(_)
        | CostPart::ItsManaCost
        | CostPart::ManaCostOf(_)
        | CostPart::PaidCardManaCost
        | CostPart::DiscardHand
        | CostPart::RevealHand
        | CostPart::GetPoison(_)
        | CostPart::Granter(_)
        | CostPart::UnattachFromSource(_)
        // A scripted result comes up on a die of any size.
        | CostPart::RollDie(_)
        // A type is chosen or the part is gone.
        | CostPart::BeholdMany { count: 0, .. } => Vec::new(),
        CostPart::DiscardAtRandom(n) => unsigned(n)
            .filter(|&n| n > 0)
            .map(|n| (n.to_string(), CostPart::DiscardAtRandom(n)))
            .collect(),
        CostPart::Life(n) => number(n, CostPart::Life),
        CostPart::OpponentGainsLife(n) => number(n, CostPart::OpponentGainsLife),
        CostPart::EachOtherPlayerGainsLife(n) => (number(n, CostPart::EachOtherPlayerGainsLife)
            .into_iter())
        .chain([("one opponent".to_owned(), CostPart::OpponentGainsLife(n))])
        .collect(),
        CostPart::TargetOpponentDraws(n) => number(n, CostPart::TargetOpponentDraws),
        CostPart::DiscardAtRandomX => {
            vec![("1 card".to_owned(), CostPart::DiscardAtRandom(1))]
        }
        CostPart::LifeX => vec![("1 life".to_owned(), CostPart::Life(1))],
        CostPart::LifeFor(&amount) => for_amount(amount, CostPart::LifeFor),
        CostPart::GenericMana(&amount) => for_amount(amount, CostPart::GenericMana),
        CostPart::GenericFor(&amount) => for_amount(amount, CostPart::GenericFor),
        CostPart::ManaForEach(color, &amount) => operands::amounts(amount)
            .into_iter()
            .map(|(name, amount)| (name, CostPart::ManaForEach(color, super::leak(amount))))
            .collect(),
        CostPart::PayCounters(..) | CostPart::PayCountersFor(..) | CostPart::PayCountersX(_) => {
            own_counters(part)
        }
        CostPart::Loyalty(n) => signed(n)
            .map(|value| (value.to_string(), CostPart::Loyalty(value)))
            .collect(),
        // Blight's neighbours are the N on each side of it, another counter kind, and filter changes.
        CostPart::Chosen(CostAction::PutCounters(kind, n), chosen) => {
            let mut out = put_counters(kind, n, false, |kind, n| {
                CostPart::Chosen(CostAction::PutCounters(kind, n), chosen)
            });
            out.extend(chosen_filters(chosen, |chosen| {
                CostPart::Chosen(CostAction::PutCounters(kind, n), chosen)
            }));
            out
        }
        // "Blight X": one counter whatever X is, another kind of counter, and filter changes.
        CostPart::Chosen(CostAction::PutXCounters(kind), chosen) => {
            let one = CostPart::Chosen(CostAction::PutCounters(kind, 1), chosen);
            let mut out = vec![("1 counter".to_owned(), one)];
            out.extend(operands::counters(kind).into_iter().map(|(name, kind)| {
                (
                    name,
                    CostPart::Chosen(CostAction::PutXCounters(kind), chosen),
                )
            }));
            out.extend(chosen_filters(chosen, |chosen| {
                CostPart::Chosen(CostAction::PutXCounters(kind), chosen)
            }));
            out
        }
        // "Remove two +1/+1 counters from among": the kind too.
        CostPart::Chosen(action @ CostAction::RemoveCounter(Some(kind)), chosen) => {
            let mut out = chosen_changes(action, chosen);
            out.extend(operands::counters(kind).into_iter().map(|(name, kind)| {
                let action = CostAction::RemoveCounter(Some(kind));
                (name, CostPart::Chosen(action, chosen))
            }));
            out
        }
        // "Sacrifice a Swamp and a Forest": the kinds are the filter too, and either alone.
        CostPart::Chosen(CostAction::Sacrifice, chosen)
            if let Measure::EachOf(kinds) = chosen.measure =>
        {
            let mut out = one_of_each(kinds, chosen.zone, CostPart::sacrifice_one_of_each);
            out.extend(
                (kinds.iter().enumerate()).map(|(index, &kind)| {
                    (format!("only kind {index}"), CostPart::sacrifice(kind))
                }),
            );
            out
        }
        CostPart::Chosen(action, chosen) => chosen_changes(action, chosen),
        // Craft's materials: how many and which filter.
        CostPart::Materials(chosen) => {
            let mut out: Neighbours<CostPart> = match chosen.measure {
                Measure::Count(n) => unsigned(n)
                    .map(|n| {
                        let measure = Measure::Count(n);
                        let chosen = vellum_card::Chosen { measure, ..chosen };
                        (n.to_string(), CostPart::Materials(chosen))
                    })
                    .collect(),
                // As many, with no word of their card types.
                Measure::SharedCardType(n) => {
                    let measure = Measure::Count(n);
                    let any = vellum_card::Chosen { measure, ..chosen };
                    vec![("any types".to_owned(), CostPart::Materials(any))]
                }
                // "A Dinosaur, a Merfolk, a Pirate, and a Vampire": the kinds are the filter too.
                Measure::EachOf(kinds) => {
                    return one_of_each(kinds, Zone::Graveyard, |kinds| {
                        CostPart::Materials(vellum_card::Chosen::materials_of_each(kinds))
                    });
                }
                _ => Vec::new(),
            };
            out.extend(chosen_filters(chosen, CostPart::Materials));
            out
        }
        // "Choose a creature you control or a warped creature card": one alternative alone, and
        // each alternative's filter.
        CostPart::Choose(&objects) => chosen_objects(objects)
            .into_iter()
            .map(|(name, objects)| (name, CostPart::Choose(leak(objects))))
            .collect(),
        CostPart::ManaForOthersInGraveyard(&quality) => {
            targets::filters_in(quality, targets::Scope::for_zone(Zone::Graveyard))
                .into_iter()
                .map(|(name, quality)| (name, CostPart::ManaForOthersInGraveyard(leak(quality))))
                .collect()
        }
        CostPart::Behold(&quality) => {
            targets::filters_in(quality, targets::Scope::for_zone(Zone::Hand))
                .into_iter()
                .map(|(name, quality)| (name, CostPart::Behold(super::leak(quality))))
                .collect()
        }
        // The same cost with no exile, and with each neighbour of its quality.
        CostPart::BeholdAndExile(quality) => {
            let scope = targets::Scope::for_zone(Zone::Hand);
            (targets::filters_in(*quality, scope).into_iter())
                .map(|(name, quality)| (name, CostPart::BeholdAndExile(super::leak(quality))))
                .chain([("without the exile".to_owned(), CostPart::Behold(quality))])
                .collect()
        }
        // One more or fewer, each neighbour of the quality, and of any type or of one named.
        CostPart::BeholdMany {
            filter,
            count,
            choose_type,
        } => {
            let many = |filter, count, choose_type| CostPart::BeholdMany {
                filter,
                count,
                choose_type,
            };
            let scope = targets::Scope::for_zone(Zone::Hand);
            (targets::filters_in(*filter, scope).into_iter())
                .map(|(name, filter)| (name, many(leak(filter), count, choose_type)))
                .chain(
                    unsigned(count)
                        .filter(|&n| n > 0)
                        .map(|n| (format!("beholds {n}"), many(filter, n, choose_type))),
                )
                // Objects that are all Elementals always share a type to name.
                .chain((!matches!(filter, Filter::SubtypeWord(_))).then(|| {
                    (
                        "other choice of a type".to_owned(),
                        many(filter, count, !choose_type),
                    )
                }))
                .collect()
        }
        CostPart::OneOf(options) => {
            let mut out = Vec::new();
            for (index, &option) in options.iter().enumerate() {
                for (_, name, changed) in costs(option, true, false, |_| true) {
                    let mut options = options.to_vec();
                    options[index] = changed;
                    out.push((
                        format!("option {index} {name}"),
                        CostPart::OneOf(leak_slice(options)),
                    ));
                }
            }
            out
        }
    }
}

/// The neighbours of a part that takes one object of each of `kinds` in `zone`
/// ([`Measure::EachOf`]), which `part` makes of the kinds: each kind left out, while two are left,
/// and each kind with its filter changed.
fn one_of_each(
    kinds: &'static [Filter],
    zone: Zone,
    part: impl Fn(&'static [Filter]) -> CostPart,
) -> Neighbours<CostPart> {
    let build = |kinds: Vec<Filter>| part(leak_slice(kinds));
    let mut out = Vec::new();
    for (index, &kind) in kinds.iter().enumerate() {
        if kinds.len() > 2 {
            let mut rest = kinds.to_vec();
            rest.remove(index);
            out.push((format!("without kind {index}"), build(rest)));
        }
        let scope = targets::Scope::for_zone(zone);
        for (name, changed) in targets::filters_in(kind, scope) {
            let mut kinds = kinds.to_vec();
            kinds[index] = changed;
            out.push((format!("kind {index} {name}"), build(kinds)));
        }
    }
    out
}

/// The neighbours of what a [`CostPart::Choose`] names.
fn chosen_objects(objects: Objects) -> Neighbours<Objects> {
    if let Objects::And(one, other) = objects {
        let mut out = vec![
            ("only the first".to_owned(), *one),
            ("only the second".to_owned(), *other),
        ];
        out.extend(
            (chosen_objects(*one).into_iter())
                .map(|(name, one)| (format!("first {name}"), Objects::And(leak(one), other))),
        );
        out.extend(
            (chosen_objects(*other).into_iter())
                .map(|(name, other)| (format!("second {name}"), Objects::And(one, leak(other)))),
        );
        out
    } else if let Objects::All { zone, filter } = objects {
        targets::filters_in(filter, targets::Scope::for_zone(zone))
            .into_iter()
            .map(|(name, filter)| (name, Objects::All { zone, filter }))
            .collect()
    } else {
        Vec::new()
    }
}

type MeasureSpec = (u8, fn(u8) -> Measure);

fn chosen_changes(action: CostAction, chosen: vellum_card::Chosen) -> Neighbours<CostPart> {
    let mut out = Vec::new();
    // As many, with no word of their names or their types.
    if let Measure::SameName(n) | Measure::SharedCreatureType(n) = chosen.measure {
        let measure = Measure::Count(n);
        let any = vellum_card::Chosen { measure, ..chosen };
        let name = if matches!(chosen.measure, Measure::SameName(_)) {
            "any names"
        } else {
            "any types"
        };
        out.push((name.to_owned(), CostPart::Chosen(action, any)));
    }
    if chosen.measure == Measure::HalfUp {
        out.extend(
            [("all", Measure::All), ("one", Measure::Count(1))].map(|(name, measure)| {
                let other = vellum_card::Chosen { measure, ..chosen };
                (name.to_owned(), CostPart::Chosen(action, other))
            }),
        );
    }
    // As many, with no word of their colors.
    if let Measure::SharedColor(n) = chosen.measure {
        let measure = Measure::Count(n);
        let any = vellum_card::Chosen { measure, ..chosen };
        out.push(("any colors".to_owned(), CostPart::Chosen(action, any)));
    }
    let measure_count: Option<MeasureSpec> = match chosen.measure {
        Measure::Count(n) => Some((n, Measure::Count)),
        Measure::TotalPower(n) => Some((n, Measure::TotalPower)),
        Measure::ForGeneric(n) => Some((n, Measure::ForGeneric)),
        Measure::CardTypes(n) => Some((n, Measure::CardTypes)),
        Measure::TotalManaValue(n) => Some((n, Measure::TotalManaValue)),
        Measure::AtLeast(n) => Some((n, Measure::AtLeast)),
        Measure::DifferentNames(n) => Some((n, Measure::DifferentNames)),
        Measure::SharedColor(n) => Some((n, Measure::SharedColor)),
        // The X announced is no number of the card's. No printed cost has the others: convoke's
        // part is the rules', not a face's, and harmonize's "up to one" is its keyword's.
        Measure::ForGenericX
        // Its colors make it no `fn(u8) -> Measure`: below.
        | Measure::ManaSymbols(..)
        // The rules pair a card with one other, so no other number is a cost.
        | Measure::SameName(_)
        | Measure::SharedCreatureType(_)
        // Only craft's materials share a card type.
        | Measure::SharedCardType(_)
        | Measure::ForMana
        | Measure::UpTo(_)
        | Measure::All
        // All of them, and one, instead: above.
        | Measure::HalfUp
        | Measure::ExactlyX
        | Measure::CountOf(_)
        // One of each kind changes its kinds ([`one_of_each`]).
        | Measure::EachOf(_)
        | Measure::TotalManaValueX => None,
        // Fixed evidence instead: none, and one more than none.
        Measure::TargetsManaValue => Some((1, Measure::TotalManaValue)),
    };
    if let Measure::ManaSymbols(symbols, colors) = chosen.measure {
        out.extend(unsigned(symbols).map(|n| {
            let measure = Measure::ManaSymbols(n, colors);
            let other = vellum_card::Chosen { measure, ..chosen };
            (n.to_string(), CostPart::Chosen(action, other))
        }));
    }
    if let Some((count, measure)) = measure_count {
        out.extend(unsigned(count).map(|n| {
            (
                n.to_string(),
                CostPart::Chosen(
                    action,
                    vellum_card::Chosen {
                        measure: measure(n),
                        ..chosen
                    },
                ),
            )
        }));
        // As many, with no word of their names.
        if let Measure::DifferentNames(n) = chosen.measure {
            let measure = Measure::Count(n);
            let any = vellum_card::Chosen { measure, ..chosen };
            out.push(("any names".to_owned(), CostPart::Chosen(action, any)));
        }
        if chosen.zone == Zone::Battlefield {
            let other = match action {
                CostAction::Tap if matches!(chosen.measure, Measure::Count(_)) => {
                    Some(CostAction::Sacrifice)
                }
                CostAction::Sacrifice => Some(CostAction::Tap),
                _ => None,
            };
            if let Some(other) = other {
                out.push((format!("{other:?}"), CostPart::Chosen(other, chosen)));
            }
        }
    }
    // Evidence of a spell's targets takes any cards, as the engine reads it: it has no filter to
    // change.
    if !matches!(chosen.measure, Measure::TargetsManaValue) {
        out.extend(chosen_filters(chosen, |chosen| {
            CostPart::Chosen(action, chosen)
        }));
    }
    out
}

fn chosen_filters(
    chosen: vellum_card::Chosen,
    build: impl Fn(vellum_card::Chosen) -> CostPart,
) -> Neighbours<CostPart> {
    targets::filters_in(chosen.filter, targets::Scope::for_zone(chosen.zone))
        .into_iter()
        .map(|(name, filter)| (name, build(vellum_card::Chosen { filter, ..chosen })))
        .collect()
}

fn put_counters(
    kind: vellum_card::CounterKind,
    n: u8,
    nonzero: bool,
    build: impl Fn(vellum_card::CounterKind, u8) -> CostPart,
) -> Neighbours<CostPart> {
    let mut out: Neighbours<CostPart> = unsigned(n)
        .filter(|&v| !nonzero || v >= 1)
        .map(|v| (format!("put {v}"), build(kind, v)))
        .collect();
    out.extend(
        operands::counters(kind)
            .into_iter()
            .map(|(name, kind)| (name, build(kind, n))),
    );
    out
}

/// One card more or fewer, a card of any kind, and cards that their player chooses.
fn graveyard_top(count: u8, filter: Filter) -> Neighbours<CostPart> {
    let mut out: Neighbours<CostPart> = unsigned(count)
        .filter(|&count| count > 0)
        .map(|count| {
            let part = CostPart::ExileTopOfGraveyard { count, filter };
            (count.to_string(), part)
        })
        .collect();
    if filter != Filter::Any {
        let any = Filter::Any;
        out.push((
            "of any kind".to_owned(),
            CostPart::ExileTopOfGraveyard { count, filter: any },
        ));
    }
    out.push((
        "of its player's choice".to_owned(),
        CostPart::exile(count, Zone::Graveyard, filter),
    ));
    out
}
