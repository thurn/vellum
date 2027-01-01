//! Neighbours of stack instructions, cast offers and casting permissions.

use vellum_card::CastBudget;
use vellum_card::{
    CastFace, CastTerms, Duration, Effect, FlashbackCost, GraveyardKeyword, ManaCost, Objects,
    StackEffect, TargetChange,
};

use super::super::super::here;
use super::super::super::operands::{
    conditions_matching, fixed_object, objects_in, objects_of, valid_objects,
};
use super::super::super::targets::{Scope, filters_matching};
use super::{Kind, leak};

/// Ward reads the cost on the ability. A change of targets can name only a spell
/// or ability on the stack, control is gained only of a target spell, and rebound is given only to the spell that triggered. When there
/// is no other target, omit the instruction.
pub(super) fn on_stack(instruction: StackEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    let mut found = Vec::new();
    if let StackEffect::GainControl { of } = instruction {
        let take = |of| Effect::OnStack(StackEffect::GainControl { of });
        let alternatives = valid_objects(of, &take);
        if alternatives.is_empty() {
            fixed_object(of);
        } else {
            for (name, other) in here("Objects", &of, alternatives) {
                found.push((name, take(other)));
            }
        }
    }
    if let StackEffect::CounterToLibraryEnd(spell) = instruction {
        let on_top = Effect::CounterInto {
            spells: spell,
            zone: vellum_card::Zone::Library,
        };
        add(Kind::Destination, "always on top".to_owned(), on_top);
    }
    if let StackEffect::CounterToLibraryBottom(spell) = instruction {
        let on_top = Effect::CounterInto {
            spells: spell,
            zone: vellum_card::Zone::Library,
        };
        add(Kind::Destination, "on top".to_owned(), on_top);
        add(
            Kind::Destination,
            "to the graveyard".to_owned(),
            Effect::Counter(spell),
        );
    }
    if let StackEffect::CounterThenMayCopy { spell, condition } = instruction {
        let copy = |spell, condition| {
            Effect::OnStack(StackEffect::CounterThenMayCopy { spell, condition })
        };
        let alternatives = valid_objects(spell, &|o| copy(o, condition));
        if alternatives.is_empty() {
            fixed_object(spell);
        } else {
            for (name, other) in here("Objects", &spell, alternatives) {
                found.push((name, copy(other, condition)));
            }
        }
        let valid = |c| super::super::accepted(copy(spell, leak(c)));
        for (name, changed) in conditions_matching(*condition, &valid) {
            add(Kind::EffectCondition, name, copy(spell, leak(changed)));
        }
        add(
            Kind::SequenceStep,
            "counter without a copy".to_owned(),
            Effect::Counter(spell),
        );
    }
    if let StackEffect::CopyForEachPermanentOrPlayer(of) = instruction {
        // One copy that keeps its target, in place of one for each other target.
        add(
            Kind::SequenceStep,
            "one copy with the same target".to_owned(),
            vellum_card::prelude::copy_spell_keeping_targets(of),
        );
    }
    copy_controlled(instruction, add);
    if let StackEffect::ChangeTargets { of, how } = instruction {
        let change = |of, how| Effect::OnStack(StackEffect::ChangeTargets { of, how });
        let alternatives = valid_objects(of, &|o| change(o, how));
        if alternatives.is_empty() {
            fixed_object(of);
        } else {
            for (name, other) in here("Objects", &of, alternatives) {
                found.push((name, change(other, how)));
            }
        }
        // Without "the new target must be a player", a planeswalker could be chosen.
        if how == TargetChange::ChangeTheTargetToPlayer {
            let any = change(of, TargetChange::ChangeTheTarget);
            found.push(("change the target to anything".to_owned(), any));
        }
        if let TargetChange::ChangeOneTo(to) = how {
            let redirect = |o| change(of, TargetChange::ChangeOneTo(o));
            for (name, other) in objects_in(to, &redirect) {
                found.push((name, redirect(other)));
            }
        }
        if let TargetChange::ChangeAllTo(to) = how {
            let redirect = |o| change(of, TargetChange::ChangeAllTo(o));
            for (name, other) in objects_in(to, &redirect) {
                found.push((name, redirect(other)));
            }
        }
    }
    // "For each other creature you control that the spell could target": other permanents. A copy
    // for one permanent is only omitted.
    if let StackEffect::CopyTargeting { of, to } = instruction
        && !matches!(to, Objects::This | Objects::Those)
    {
        let copy = |to| Effect::OnStack(StackEffect::CopyTargeting { of, to });
        for (name, other) in objects_in(to, &copy) {
            found.push((name, copy(other)));
        }
    }
    if let StackEffect::CopyForEachLegal { of, among } = instruction {
        let copy = |among| {
            let among = leak(among);
            Effect::OnStack(StackEffect::CopyForEachLegal { of, among })
        };
        for (name, other) in objects_in(*among, &copy) {
            found.push((name, copy(other)));
        }
    }
    if found.is_empty() {
        add(
            Kind::SequenceStep,
            "omit the stack instruction".to_owned(),
            Effect::NOTHING,
        );
    }
    for (name, effect) in found {
        add(Kind::EffectObjects, name, effect);
    }
}

/// A permission for other cards. One that lasts until the end of the next turn also lasts
/// until the end of this one instead, which shows in the next turn, or until the next end step,
/// which shows in that end step. One that lasts while its source is controlled also lasts for
/// this turn or for good, and one until your next turn for this turn alone.
pub(super) fn permit_cast(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::PermitCast {
        player,
        cards,
        duration,
        terms,
    } = *effect
    else {
        return;
    };
    let permit = |cards, duration| Effect::PermitCast {
        player,
        cards,
        duration,
        terms,
    };
    for (name, cards) in objects_in(cards, &|cards| permit(cards, duration)) {
        add(Kind::EffectObjects, name, permit(cards, duration));
    }
    // Plot and foretell both grant permission on a later turn. Increase the cost of
    // that cast while keeping the same cards, status and turn restriction.
    if terms.later_turns
        && let Some(costs_more) = terms.costs_more.checked_add(1)
    {
        add(
            Kind::FreeCast,
            format!("costs {costs_more} more"),
            Effect::PermitCast {
                player,
                cards,
                duration,
                terms: terms.costing_more(costs_more),
            },
        );
    }
    // The increase that a target takes off: always paid, and never.
    if terms.costs_more_unless.is_some() {
        for (name, costs_more) in [
            ("costs more whatever it targets", terms.costs_more),
            ("costs no more", 0),
        ] {
            add(
                Kind::FreeCast,
                name.to_owned(),
                Effect::PermitCast {
                    player,
                    cards,
                    duration,
                    terms: CastTerms {
                        costs_more,
                        costs_more_unless: None,
                        ..terms
                    },
                },
            );
        }
    }
    // The alternative cost, one generic mana more.
    if let Some(cost) = terms.instead
        && let Some(generic) = cost.generic.checked_add(1)
    {
        add(
            Kind::FreeCast,
            format!("for {{{generic}}} instead"),
            Effect::PermitCast {
                player,
                cards,
                duration,
                terms: CastTerms {
                    instead: Some(ManaCost { generic, ..cost }),
                    ..terms
                },
            },
        );
    }
    for (name, terms) in other_terms(terms) {
        add(
            Kind::FreeCast,
            name.to_owned(),
            Effect::PermitCast {
                player,
                cards,
                duration,
                terms,
            },
        );
    }
    for &other in other_durations(duration) {
        add(
            Kind::ModifyDuration,
            format!("lasting {other:?}"),
            permit(cards, other),
        );
    }
}

/// Durations of a permission to cast that a turn or two of play tells from `duration`.
const fn other_durations(duration: Duration) -> &'static [Duration] {
    match duration {
        Duration::EndOfYourNextTurn | Duration::UntilTheirNextEndStep => {
            &[Duration::EndOfTurn, Duration::UntilYourNextEndStep]
        }
        // The ability's controller in place of the player permitted, and one turn alone. Until your
        // next turn: this turn alone, or through that turn.
        Duration::EndOfTheirNextTurn | Duration::UntilYourNextTurn => {
            &[Duration::EndOfTurn, Duration::EndOfYourNextTurn]
        }
        // Through the whole of that turn, which shows after its combat, and not into that turn.
        Duration::ThroughNextCombat(_) => {
            &[Duration::EndOfYourNextTurn, Duration::UntilYourNextTurn]
        }
        // One until another card is exiled also lasts for good, which shows as that card is,
        // or until this turn ends, which shows on the next.
        Duration::UntilAnotherExiledWithThis => &[Duration::Indefinite, Duration::EndOfTurn],
        // One bound to the source lasts past the turn, and ends once the source leaves.
        Duration::WhileSource(_) => &[Duration::EndOfTurn, Duration::Indefinite],
        _ => &[],
    }
}

/// A permission under which some spells are free: other cards, other spells free, and none.
pub(super) fn permit_free_for(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::PermitCastFreeFor {
        player,
        cards,
        duration,
        terms,
        free_for,
    } = *effect
    else {
        return;
    };
    let permit = |cards, free_for| Effect::PermitCastFreeFor {
        player,
        cards,
        duration,
        terms,
        free_for,
    };
    for (name, cards) in objects_in(cards, &|cards| permit(cards, free_for)) {
        add(Kind::EffectObjects, name, permit(cards, free_for));
    }
    let valid = |filter| super::super::accepted(permit(cards, leak(filter)));
    for (name, filter) in filters_matching(*free_for, Scope::Stack, &valid) {
        add(
            Kind::FreeCast,
            format!("free for {name}"),
            permit(cards, leak(filter)),
        );
    }
    add(
        Kind::FreeCast,
        "no spell free".to_owned(),
        Effect::PermitCast {
            player,
            cards,
            duration,
            terms: *terms,
        },
    );
}

/// "During your turn", dropped, and waterbending for the mana value replaced by a free cast and
/// by the mana cost. Mana of any type for the spell becomes mana of its own colors.
fn other_terms(terms: CastTerms) -> Vec<(&'static str, CastTerms)> {
    let mut out = Vec::new();
    if terms.mandatory {
        let mandatory = false;
        out.push(("if they choose to", CastTerms { mandatory, ..terms }));
    }
    if terms.mana_only_from_lands {
        let mana_only_from_lands = false;
        out.push((
            "with any mana",
            CastTerms {
                mana_only_from_lands,
                ..terms
            },
        ));
    }
    if terms.during_your_turn {
        let during_your_turn = false;
        out.push((
            "on any turn",
            CastTerms {
                during_your_turn,
                ..terms
            },
        ));
    }
    if terms.waterbends_mana_value {
        let cost = CastTerms {
            waterbends_mana_value: false,
            ..terms
        };
        out.push(("for nothing instead", cost.free()));
        out.push(("for its mana cost", cost));
    }
    if terms.counters_for_mana_value.is_some() {
        let cost = CastTerms {
            counters_for_mana_value: None,
            ..terms
        };
        out.push(("for no counters", cost.free()));
        out.push(("for its mana cost rather than counters", cost));
    }
    if terms.any_mana {
        let any_mana = false;
        out.push(("paying its own colors", CastTerms { any_mana, ..terms }));
    }
    if terms.any_color {
        let own = CastTerms {
            any_color: false,
            ..terms
        };
        out.push(("paying its own colors", own));
        out.push(("mana of any type", own.any_mana()));
    }
    if terms.colorless_any_color {
        let own = CastTerms {
            colorless_any_color: false,
            ..terms
        };
        out.push(("colorless mana as itself", own));
        out.push(("mana of any type", own.any_mana()));
    }
    if terms.pay_life_mana_value {
        let cost = CastTerms {
            pay_life_mana_value: false,
            ..terms
        };
        out.push(("for no life", cost.free()));
        out.push(("for its mana cost rather than life", cost));
    }
    if terms.bottomed_instead {
        let stays = CastTerms {
            bottomed_instead: false,
            ..terms
        };
        out.push(("not put into a library instead", stays));
        out.push(("exiled instead", stays.exiled_instead()));
    }
    // Every spell from among the cards, not one.
    if terms.max_casts.is_some() {
        let max_casts = None;
        out.push(("any number of spells", CastTerms { max_casts, ..terms }));
    }
    if terms.affinity.is_some() {
        let affinity = None;
        let name = if terms.gives_undaunted() {
            "without undaunted"
        } else {
            "with no affinity"
        };
        out.push((name, CastTerms { affinity, ..terms }));
    }
    if terms.spell.is_some() {
        let spell = None;
        out.push(("any kind of spell", CastTerms { spell, ..terms }));
    }
    if terms.adventure_only {
        let adventure_only = false;
        out.push((
            "as either face",
            CastTerms {
                adventure_only,
                ..terms
            },
        ));
    }
    out
}

/// The keyword given to other cards, the other keyword given instead, and flashback for another
/// cost.
pub(super) fn graveyard_cast(
    objects: Objects,
    keyword: GraveyardKeyword,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let gain = |objects, keyword| Effect::GainGraveyardCast { objects, keyword };
    objects_of(objects, |objects| gain(objects, keyword), add);
    let other = match keyword {
        GraveyardKeyword::Flashback(_) => GraveyardKeyword::Harmonize,
        GraveyardKeyword::Harmonize => GraveyardKeyword::Flashback(FlashbackCost::ItsManaCost),
    };
    add(Kind::Keyword, other.name().to_owned(), gain(objects, other));
    if let GraveyardKeyword::Flashback(cost) = keyword {
        let (name, cost) = match cost {
            FlashbackCost::ItsManaCost => ("flashback {0}", FlashbackCost::Generic(0)),
            FlashbackCost::Generic(_) | FlashbackCost::Mana(_) => {
                ("flashback for its mana cost", FlashbackCost::ItsManaCost)
            }
        };
        let flashback = GraveyardKeyword::Flashback(cost);
        add(Kind::Amount, name.to_owned(), gain(objects, flashback));
    }
    if let GraveyardKeyword::Flashback(FlashbackCost::Mana(cost)) = keyword {
        let more = FlashbackCost::Mana(ManaCost {
            generic: cost.generic + 1,
            ..cost
        });
        let keyword = GraveyardKeyword::Flashback(more);
        let name = "flashback for {1} more".to_owned();
        add(Kind::Amount, name, gain(objects, keyword));
    }
}

/// `effect`, an offer to cast any number of spells, for one spell.
fn one_spell(effect: &Effect) -> Effect {
    let mut one = *effect;
    if let Effect::MayCast { any_number, .. } = &mut one {
        *any_number = false;
    }
    one
}

/// `effect`, an offer to cast for a substitute for the mana cost, for the mana cost itself.
fn paying_mana(effect: &Effect) -> Effect {
    let mut paying = *effect;
    if let Effect::MayCast { instead, .. } = &mut paying {
        *instead = None;
    }
    paying
}

/// `terms` of a cast paid with generic mana rather than the mana cost, for one mana more and for
/// the mana cost itself.
fn other_prices(terms: CastTerms) -> impl Iterator<Item = (String, CastTerms)> {
    let cost = terms.instead;
    cost.into_iter().flat_map(move |cost| {
        let generic = cost.generic.saturating_add(1);
        let more = Some(ManaCost { generic, ..cost });
        [
            (format!("for {{{generic}}} instead"), more),
            ("for its mana cost".to_owned(), None),
        ]
        .map(|(name, instead)| (name, CastTerms { instead, ..terms }))
    })
}

/// `terms` that lower a cost, with nothing taken off, and one mana less and one more than they say.
fn other_reductions(terms: CastTerms) -> impl Iterator<Item = (u8, CastTerms)> {
    let less = terms.costs_less;
    (less > 0)
        .then(|| [0, less - 1, less + 1])
        .into_iter()
        .flatten()
        .map(move |costs_less| {
            let priced = CastTerms {
                costs_less,
                ..terms
            };
            (costs_less, priced)
        })
        .filter(|(costs_less, priced)| *costs_less == 0 || priced.reduction().is_some())
}

/// `terms` that ask for more mana beside the spell's other costs, without it.
fn without_surcharge(terms: CastTerms) -> Option<CastTerms> {
    terms.surcharge.map(|_| CastTerms {
        surcharge: None,
        ..terms
    })
}

/// The terms with the spell exiled otherwise than they say: of any kind of spell where they name
/// one, and not at all.
fn other_exiles(terms: CastTerms) -> Vec<(&'static str, CastTerms)> {
    let mut out = Vec::new();
    if terms.exiled_if.is_some() {
        let exiled_if = None;
        out.push(("any spell exiled instead", CastTerms { exiled_if, ..terms }));
    }
    if terms.exiled_instead {
        let (exiled_instead, exiled_if) = (false, None);
        let stays = CastTerms {
            exiled_instead,
            exiled_if,
            ..terms
        };
        out.push(("not exiled instead", stays));
    }
    out
}

/// A free cast becomes one that pays, and one that pays a free one. An offer that casts face
/// down or is limited by the mana spent on X also casts face up, and flips that limit. A spell that would be exiled instead goes to the
/// graveyard.
pub(super) fn may_cast(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::MayCast {
        player,
        card,
        terms,
        free_below,
        copy,
        face,
        within_x,
        any_number,
        instead,
    } = *effect
    else {
        return;
    };
    let terms = *terms;
    let offer = |card, terms: CastTerms, free_below, face, within_x| Effect::MayCast {
        player,
        card,
        terms: leak(terms),
        free_below,
        copy,
        face,
        within_x,
        any_number,
        // A free cast is paid no substitute.
        instead: if terms.free { None } else { instead },
    };
    if any_number {
        add(Kind::FreeCast, "one spell".to_owned(), one_spell(effect));
    }
    if instead.is_some() {
        add(
            Kind::FreeCast,
            "instead: None".to_owned(),
            paying_mana(effect),
        );
    }
    objects_of(
        card,
        |other| offer(other, terms, free_below, face, within_x),
        add,
    );
    let paid = CastTerms {
        free: !terms.free,
        counters_for_mana_value: None,
        instead: None,
        ..terms
    };
    add(
        Kind::FreeCast,
        format!("free: {}", !terms.free),
        offer(card, paid, None, face, within_x),
    );
    let others = (other_terms(terms).into_iter()).map(|(name, terms)| (name.to_owned(), terms));
    for (name, terms) in others.chain(other_prices(terms)) {
        add(
            Kind::FreeCast,
            name,
            offer(card, terms, free_below, face, within_x),
        );
    }
    for (costs_less, priced) in other_reductions(terms) {
        add(
            Kind::FreeCast,
            format!("costs {costs_less} less"),
            offer(card, priced, free_below, face, within_x),
        );
    }
    if let Some(cheaper) = without_surcharge(terms) {
        add(
            Kind::FreeCast,
            "for no more mana".to_owned(),
            offer(card, cheaper, free_below, face, within_x),
        );
    }
    for (name, stays) in other_exiles(terms) {
        add(
            Kind::FreeCast,
            name.to_owned(),
            offer(card, stays, free_below, face, within_x),
        );
    }
    if let Some(below) = free_below {
        for (name, below) in super::super::super::operands::amounts_matching(below, &|below| {
            super::super::accepted(offer(card, terms, Some(below), face, within_x))
        }) {
            add(
                Kind::Amount,
                format!("free below {name}"),
                offer(card, terms, Some(below), face, within_x),
            );
        }
    }
    // Suspend plays the card it is on, which differs from casting it only for a card with a land
    // face, and a card that prints suspend has none.
    let suspend = face == CastFace::Played && card == Objects::This;
    if (face != CastFace::Up && !suspend) || within_x {
        let up = offer(card, terms, free_below, CastFace::Up, within_x);
        add(Kind::FreeCast, "face: Up".to_owned(), up);
        let limit = offer(card, terms, free_below, face, !within_x);
        add(Kind::FreeCast, format!("within_x: {}", !within_x), limit);
    }
}

/// [`Effect::MayCastUpTo`]: one cast more and one fewer, a total mana value one more and one
/// less where it has one, and no offer at all.
pub(super) fn may_cast_up_to(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::MayCastUpTo {
        player,
        cards,
        terms,
        max,
    } = effect
    else {
        return;
    };
    let with = |max| Effect::MayCastUpTo {
        player,
        cards,
        terms,
        max,
    };
    let omitted = "omit the casts".to_owned();
    // "Cast the copies if able" states no number of spells.
    if max.if_able {
        add(Kind::SequenceStep, omitted, Effect::NOTHING);
        return;
    }
    let near = [max.spells.saturating_add(1), max.spells.saturating_sub(1)];
    // "Any number of spells" states no number to change.
    for spells in near
        .into_iter()
        .filter(|_| max.spells != CastBudget::ANY_NUMBER)
    {
        let effect = with(CastBudget { spells, ..max });
        add(Kind::Amount, format!("up to {spells}"), effect);
    }
    if max.within_x {
        let effect = with(CastBudget {
            within_x: false,
            ..max
        });
        add(Kind::Amount, "any total mana value".to_owned(), effect);
    }
    if let Some(total) = max.total_mana_value {
        for total in [total.saturating_add(1), total.saturating_sub(1)] {
            let effect = with(CastBudget {
                total_mana_value: Some(total),
                ..max
            });
            add(Kind::Amount, format!("total mana value {total}"), effect);
        }
    }
    add(Kind::SequenceStep, omitted, Effect::NOTHING);
}

/// In place of a copy of everything its controller has on the stack, the copy of the spell that
/// made the ability trigger, and of nothing else.
fn copy_controlled(instruction: StackEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    if matches!(instruction, StackEffect::CopyControlledExceptSelf) {
        add(
            Kind::SequenceStep,
            "copy the triggering spell alone".to_owned(),
            vellum_card::prelude::copy_spell(vellum_card::Objects::TriggeredOn),
        );
    }
}
