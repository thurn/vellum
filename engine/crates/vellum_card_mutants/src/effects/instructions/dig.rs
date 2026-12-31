//! Neighbours of a look at the top of a library ([`Effect::Dig`]).

use vellum_card::ChooseTotal;
use vellum_card::{Amount, Choose, Condition, Effect, Filter, Players, PutTo, Taken, Types};

use super::super::super::operands::{amounts_matching, conditions_matching, recipients};
use super::super::super::targets::{Scope, filters_matching};
use super::super::super::{costs, here, leak};
use super::super::accepted;
use super::{Kind, player_count};

/// Changes what is taken, by its filter, its condition or how many cards are exiled face down;
/// whose library it is, where that is not the looker's; and who looks at how many cards.
#[allow(
    clippy::too_many_lines,
    reason = "one arm for each way of taking cards"
)]
pub(super) fn neighbours(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::Dig {
        player,
        library,
        look,
        take,
        top,
        top_optional,
        rest,
    } = *effect
    else {
        return;
    };
    let dig = |player, library, look, take| Effect::Dig {
        player,
        library,
        look,
        take,
        top,
        top_optional,
        rest,
    };
    let with_take = |take| dig(player, library, look, take);
    match take {
        Taken::PutIf {
            base,
            condition,
            instead,
        } => conditions_of_put(base, condition, instead, &with_take, add),
        Taken::Choose(choose) => {
            let build = |filter| with_take(Taken::Choose(leak(Choose { filter, ..*choose })));
            let found = filters_matching(choose.filter, Scope::Card, &|f| accepted(build(f)));
            for (name, changed) in found {
                add(Kind::SearchFilter, name, build(changed));
            }
            destinations(choose, &with_take, add);
            face_down_ways(choose, &with_take, add);
        }
        Taken::ChooseAmount(choose, &amount) => {
            let build = |filter| {
                let choose = leak(Choose { filter, ..*choose });
                with_take(Taken::ChooseAmount(choose, leak(amount)))
            };
            let found = filters_matching(choose.filter, Scope::Card, &|f| accepted(build(f)));
            for (name, changed) in found {
                add(Kind::SearchFilter, name, build(changed));
            }
            // One more than the amount, so the choice at the boundary is told apart.
            let more = leak(Amount::Plus(1, leak(amount)));
            let changed = with_take(Taken::ChooseAmount(choose, more));
            add(Kind::Amount, "one more".to_owned(), changed);
        }
        Taken::ChooseLooked(choose) => {
            let build = |filter| with_take(Taken::ChooseLooked(leak(Choose { filter, ..*choose })));
            for (name, changed) in
                filters_matching(choose.filter, Scope::Card, &|f| accepted(build(f)))
            {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        // A total one more and one less.
        Taken::ChooseTotal(choose) => {
            for total in [
                choose.total.saturating_add(1),
                choose.total.saturating_sub(1),
            ] {
                let changed = leak(ChooseTotal { total, ..*choose });
                let take = with_take(Taken::ChooseTotal(changed));
                add(Kind::Amount, format!("total {total}"), take);
            }
        }
        // Its filter, and the same choice among cards only looked at.
        Taken::ChooseRevealed(choose) => revealed(choose, &with_take, add),
        // Its filter, one card fewer, and a budget one more.
        Taken::ChooseRevealedTotal { choice, budget } => {
            let build = |filter| {
                let choice = leak(Choose { filter, ..*choice });
                with_take(Taken::ChooseRevealedTotal { choice, budget })
            };
            for (name, changed) in
                filters_matching(choice.filter, Scope::Card, &|f| accepted(build(f)))
            {
                add(Kind::SearchFilter, name, build(changed));
            }
            let count = choice.count.saturating_sub(1);
            let fewer = leak(Choose { count, ..*choice });
            let changed = with_take(Taken::ChooseRevealedTotal {
                choice: fewer,
                budget,
            });
            add(Kind::Amount, format!("up to {count}"), changed);
            let changed = with_take(Taken::ChooseRevealedTotal {
                choice,
                budget: leak(Amount::Plus(1, budget)),
            });
            add(Kind::Amount, "a total one more".to_owned(), changed);
        }
        Taken::FaceDownPile { chooser } => {
            let build = |chooser| with_take(Taken::FaceDownPile { chooser });
            pile_choosers(*chooser, &build, add);
        }
        // The roles the other way round: you separate and they choose.
        Taken::SeparatedBy { separator } => add(
            Kind::EffectPlayers,
            "you separate and they choose".to_owned(),
            with_take(Taken::FaceDownPile { chooser: separator }),
        ),
        // The roles the other way round: you separate and they choose.
        Taken::OpponentSeparatesPiles => add(
            Kind::EffectPlayers,
            "you separate and they choose".to_owned(),
            with_take(Taken::RevealedPiles {
                chooser: &Players::EachOpponent,
            }),
        ),
        // Every opponent expression a targeted separator has is the target itself.
        Taken::SearchOneOfTwoPiles { .. } => {}
        Taken::ExiledPiles { chooser } => {
            let build = |chooser| with_take(Taken::ExiledPiles { chooser });
            pile_choosers(*chooser, &build, add);
        }
        Taken::ExiledFaceDownPile { chooser } => {
            let build = |chooser| with_take(Taken::ExiledFaceDownPile { chooser });
            pile_choosers(*chooser, &build, add);
            add(
                Kind::Destination,
                "the other pile into the graveyard".to_owned(),
                with_take(Taken::FaceDownPile { chooser }),
            );
        }
        Taken::RevealedPiles { chooser } => {
            let build = |chooser| with_take(Taken::RevealedPiles { chooser });
            pile_choosers(*chooser, &build, add);
        }
        Taken::OneFromRevealedPileRestBottom { chooser } => {
            let build = |chooser| with_take(Taken::OneFromRevealedPileRestBottom { chooser });
            pile_choosers(*chooser, &build, add);
            add(
                Kind::Amount,
                "whole chosen pile".to_owned(),
                with_take(Taken::RevealedPiles { chooser }),
            );
        }
        Taken::IntoHand(&amount) => counts_into_hand(amount, &with_take, add),
        // One more or one less, so the spell at the boundary is told apart.
        Taken::MayCastFreeBelow(&amount) => {
            let more = Amount::Plus(1, leak(amount));
            let changed = with_take(Taken::MayCastFreeBelow(leak(more)));
            add(Kind::Amount, "casting at the number".to_owned(), changed);
            add(
                Kind::Amount,
                "casting nothing".to_owned(),
                with_take(Taken::None),
            );
        }
        Taken::MayCastFree => add(
            Kind::Amount,
            "casting nothing".to_owned(),
            with_take(Taken::None),
        ),
        Taken::RevealMayCastBelowOrHand(&amount) => {
            let more = leak(Amount::Plus(1, leak(amount)));
            let changed = with_take(Taken::RevealMayCastBelowOrHand(more));
            add(Kind::Amount, "casting at the number".to_owned(), changed);
            add(
                Kind::Amount,
                "casting nothing".to_owned(),
                with_take(Taken::None),
            );
        }
        Taken::ExileThenShare {
            filter,
            max,
            chooser,
        } => exile_then_share(*filter, max, *chooser, &with_take, add),
        Taken::RevealMayCastFreeAtMost(&amount) => {
            let more = Amount::Plus(1, leak(amount));
            let changed = with_take(Taken::RevealMayCastFreeAtMost(leak(more)));
            add(Kind::Amount, "casting above the number".to_owned(), changed);
            add(
                Kind::Amount,
                "casting nothing".to_owned(),
                with_take(Taken::None),
            );
        }
        // The second pick by its filter, and each pick left out.
        Taken::ChooseThen(first, then) => {
            let build =
                |filter| with_take(Taken::ChooseThen(first, leak(Choose { filter, ..*then })));
            for (name, changed) in
                filters_matching(then.filter, Scope::Card, &|f| accepted(build(f)))
            {
                add(Kind::SearchFilter, name, build(changed));
            }
            for (name, only) in [
                ("the second pick alone", then),
                ("the first pick alone", first),
            ] {
                add(
                    Kind::SequenceStep,
                    name.to_owned(),
                    with_take(Taken::Choose(only)),
                );
            }
        }
        // The second pick by its filter, the same picks among cards only looked at, and each
        // pick left out.
        Taken::OneOfEachThenOne {
            kinds,
            first,
            others,
        } => {
            for (name, first, others) in [
                ("none of the chosen onto the battlefield", others, others),
                ("all the chosen onto the battlefield", first, first),
            ] {
                let take = Taken::OneOfEachThenOne {
                    kinds,
                    first,
                    others,
                };
                add(Kind::SequenceStep, name.to_owned(), with_take(take));
            }
        }
        Taken::ChooseThenRevealed(first, then) => {
            let build = |filter| {
                let then = leak(Choose { filter, ..*then });
                with_take(Taken::ChooseThenRevealed(first, then))
            };
            for (name, changed) in
                filters_matching(then.filter, Scope::Card, &|f| accepted(build(f)))
            {
                add(Kind::SearchFilter, name, build(changed));
            }
            add(
                Kind::SequenceStep,
                "not revealed".to_owned(),
                with_take(Taken::ChooseThen(first, then)),
            );
            for (name, only) in [
                ("the second pick alone", then),
                ("the first pick alone", first),
            ] {
                let only = with_take(Taken::ChooseRevealed(only));
                add(Kind::SequenceStep, name.to_owned(), only);
            }
        }
        Taken::ChooseElse(first, otherwise) => first_of_two(first, otherwise, &with_take, add),
        Taken::MayTakeRevealed(filter) => {
            let build = |filter| with_take(Taken::MayTakeRevealed(filter));
            for (name, changed) in filters_matching(filter, Scope::Card, &|f| accepted(build(f))) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        Taken::RevealAllMatching { filter, to } => {
            let build = |filter| with_take(Taken::RevealAllMatching { filter, to });
            for (name, changed) in filters_matching(filter, Scope::Card, &|f| accepted(build(f))) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        Taken::RandomRevealed { filter, to } => {
            let build = |filter| with_take(Taken::RandomRevealed { filter, to });
            for (name, changed) in filters_matching(filter, Scope::Card, &|f| accepted(build(f))) {
                add(Kind::SearchFilter, name, build(changed));
            }
            add(
                Kind::SearchFilter,
                "every match".to_owned(),
                with_take(Taken::RevealAllMatching { filter, to }),
            );
        }
        Taken::OneOfEach(filter, to) => one_of_each(*filter, to, &with_take, add),
        // Hideaway's one card is its keyword's, and every other count is the card's.
        Taken::FaceDown(n) if library.is_some() => {
            for n in costs::unsigned(n).filter(|&n| n >= 1) {
                let exiles = with_take(Taken::FaceDown(n));
                add(Kind::Amount, format!("exiling {n}"), exiles);
            }
        }
        Taken::None
        | Taken::FaceDown(_)
        | Taken::OneOfEachType
        | Taken::OneOfEachColorPair
        | Taken::OneOfEachLooked(_)
        | Taken::OneOfEachCastNoncreatureType
        | Taken::ExiledOneOfEachType
        | Taken::Alternate { .. } => {}
    }
    if let Some(&whose) = library {
        for (name, whose) in recipients(whose) {
            let other = dig(player, Some(leak(whose)), look, take);
            add(Kind::EffectPlayers, format!("library of {name}"), other);
        }
        // The looker's own library instead.
        add(
            Kind::EffectPlayers,
            "their own library".to_owned(),
            dig(player, None, look, take),
        );
    }
    player_count(
        player,
        look,
        |player, look| dig(player, library, look, take),
        add,
    );
}

/// The kinds of a [`Taken::OneOfEach`] changed, and one card of any of them in place of one of
/// each.
fn one_of_each(
    filter: Filter,
    to: PutTo,
    with_take: &impl Fn(Taken) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let build = |filter| with_take(Taken::OneOfEach(leak(filter), to));
    for (name, changed) in filters_matching(filter, Scope::Card, &|f| accepted(build(f))) {
        add(Kind::SearchFilter, name, build(changed));
    }
    let one = with_take(Taken::ChooseRevealed(leak(Choose {
        count: 1,
        up_to: true,
        filter,
        to,
        different: None,
    })));
    add(Kind::Amount, "one card of any kind".to_owned(), one);
}

/// Changes which revealed cards may be picked, and picks among cards that are only looked at
/// ([`Taken::ChooseRevealed`]).
fn revealed(
    choose: &'static Choose,
    with_take: &impl Fn(Taken) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let build = |filter| with_take(Taken::ChooseRevealed(leak(Choose { filter, ..*choose })));
    for (name, changed) in filters_matching(choose.filter, Scope::Card, &|f| accepted(build(f))) {
        add(Kind::SearchFilter, name, build(changed));
    }
    let looked = with_take(Taken::Choose(choose));
    add(
        Kind::EffectPlayers,
        "looked at, not revealed".to_owned(),
        looked,
    );
}

/// Changes which cards the optional pick of a [`Taken::ChooseElse`] takes.
fn first_of_two(
    first: &'static Choose,
    otherwise: &'static Choose,
    with_take: &impl Fn(Taken) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let build = |filter| {
        let first = leak(Choose { filter, ..*first });
        with_take(Taken::ChooseElse(first, otherwise))
    };
    for (name, changed) in filters_matching(first.filter, Scope::Card, &|f| accepted(build(f))) {
        add(Kind::SearchFilter, name, build(changed));
    }
}

/// Changes which cards are exiled, how many, and who may take one ([`Taken::ExileThenShare`]).
fn exile_then_share(
    filter: Filter,
    max: u8,
    chooser: Players,
    with_take: &impl Fn(Taken) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let build = |filter, max, chooser| {
        with_take(Taken::ExileThenShare {
            filter: leak(filter),
            max,
            chooser: leak(chooser),
        })
    };
    let found = filters_matching(filter, Scope::Card, &|f| accepted(build(f, max, chooser)));
    for (name, changed) in found {
        add(Kind::SearchFilter, name, build(changed, max, chooser));
    }
    for n in costs::unsigned(max).filter(|&n| n >= 1) {
        add(
            Kind::Amount,
            format!("exiling up to {n}"),
            build(filter, n, chooser),
        );
    }
    if chooser != Players::You {
        let yours = build(filter, max, Players::You);
        add(Kind::EffectPlayers, "you choose one".to_owned(), yours);
    }
}

/// Changes who chooses between the two piles ([`Taken::FaceDownPile`], [`Taken::RevealedPiles`]).
fn pile_choosers(
    chooser: Players,
    build: &impl Fn(&'static Players) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let (name, chooser) = if chooser == Players::You {
        ("an opponent chooses the pile", &Players::EachOpponent)
    } else {
        ("you choose the pile", &Players::You)
    };
    add(Kind::EffectPlayers, name.to_owned(), build(chooser));
}

/// Changes what a picked card may do in place of going to the hand
/// ([`PutTo::BattlefieldOrHand`]): how it enters, which cards may, and on whose turn.
fn destinations(
    choose: &'static Choose,
    with_take: &impl Fn(Taken) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    if choose.to == PutTo::LandsTappedElseHand {
        for (name, to) in [
            ("every card into hand", PutTo::Hand { reveal: true }),
            (
                "every card onto the battlefield",
                PutTo::Battlefield { tapped: true },
            ),
        ] {
            let choose = leak(Choose { to, ..*choose });
            add(
                Kind::SearchFilter,
                name.to_owned(),
                with_take(Taken::Choose(choose)),
            );
        }
        return;
    }
    if let PutTo::BattlefieldOrHandIf {
        mana_value_at_most,
        haste,
    } = choose.to
    {
        for (name, most, haste) in [
            ("mana value one higher", mana_value_at_most + 1, haste),
            ("mana value one lower", mana_value_at_most - 1, haste),
            ("haste the other way", mana_value_at_most, !haste),
        ] {
            let to = PutTo::BattlefieldOrHandIf {
                mana_value_at_most: most,
                haste,
            };
            let choose = leak(Choose { to, ..*choose });
            add(
                Kind::SearchFilter,
                name.to_owned(),
                with_take(Taken::Choose(choose)),
            );
        }
        return;
    }
    let PutTo::BattlefieldOrHand {
        tapped,
        only,
        your_turn,
    } = choose.to
    else {
        return;
    };
    let offered = |tapped, only, your_turn| {
        let to = PutTo::BattlefieldOrHand {
            tapped,
            only,
            your_turn,
        };
        with_take(Taken::Choose(leak(Choose { to, ..*choose })))
    };
    let flipped = if tapped { "untapped" } else { "tapped" };
    add(
        Kind::PutTapped,
        flipped.to_owned(),
        offered(!tapped, only, your_turn),
    );
    let (name, cards) = if only == Types::NONE {
        ("only a creature card", Types::CREATURE)
    } else {
        ("any card may enter", Types::NONE)
    };
    add(
        Kind::SearchFilter,
        name.to_owned(),
        offered(tapped, cards, your_turn),
    );
    let turn = if your_turn {
        "on any turn"
    } else {
        "on your turn"
    };
    add(
        Kind::EffectCondition,
        turn.to_owned(),
        offered(tapped, only, !your_turn),
    );
}

/// Changes how the cards picked are turned face down ([`PutTo::BattlefieldFaceDown`]), to the
/// other way and to not at all, and how many are.
fn face_down_ways(
    choose: &'static Choose,
    with_take: &impl Fn(Taken) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let PutTo::BattlefieldFaceDown(way) = choose.to else {
        return;
    };
    let build = |choose| with_take(Taken::Choose(leak(choose)));
    let to = PutTo::BattlefieldFaceDown(way.other());
    let name = format!("{:?}", way.other());
    add(Kind::Keyword, name, build(Choose { to, ..*choose }));
    let to = PutTo::Battlefield { tapped: false };
    let face_up = build(Choose { to, ..*choose });
    add(Kind::Keyword, "face up".to_owned(), face_up);
    for count in costs::unsigned(choose.count).filter(|&n| n >= 1) {
        let other = build(Choose { count, ..*choose });
        add(Kind::Amount, format!("{count} of them"), other);
    }
}

/// Changes how many of the cards looked at go into the hand ([`Taken::IntoHand`]).
fn counts_into_hand(
    amount: Amount,
    with_take: &impl Fn(Taken) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let build = |n| with_take(Taken::IntoHand(leak(n)));
    let counts = if amount == Amount::X {
        let more = Amount::Plus(1, &Amount::X);
        here("Amount", &amount, vec![("X plus one".to_owned(), more)])
    } else {
        amounts_matching(amount, &|n| accepted(build(n)))
    };
    for (name, n) in counts {
        add(Kind::Amount, format!("taking {name}"), build(n));
    }
}

/// Changes the condition that says how many of the cards looked at go into the hand
/// ([`Taken::PutIf`]).
fn conditions_of_put(
    base: u8,
    condition: &'static Condition,
    instead: u8,
    with_take: &impl Fn(Taken) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let build = |c| {
        with_take(Taken::PutIf {
            base,
            condition: leak(c),
            instead,
        })
    };
    for (name, changed) in conditions_matching(*condition, &|c| accepted(build(c))) {
        add(Kind::EffectCondition, name, build(changed));
    }
}
