//! A power and toughness that count one player's permanents while the creature attacks and another's
//! while it doesn't.
//!
//! Implements: none. Says which amounts the layers and the defined power read this way.
//!
//! "As long as this creature isn't attacking, its power and toughness are each equal to the number
//! of Forests you control. As long as this creature is attacking, its power and toughness are each
//! equal to the number of Forests defending player controls." It defines the power and toughness in
//! every zone, and a card that is no permanent isn't attacking (see [CR 604.3]): "Characteristic-defining
//! abilities function in all zones."
//!
//! [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043

use vellum_card::{Amount, Condition, Filter, Objects, Players, Zone};

use super::{Settled, Unapplied, read_as_the_layer_applies, read_off_the_battlefield};

/// What `amount` is while the permanent with the ability is attacking, and what it is while that
/// permanent isn't, if it is one of two counts of permanents by that. Only the first may count what
/// "defending player" controls, since a creature that isn't attacking has no defending player (see
/// CR 508.5).
pub fn while_attacking(amount: &Amount) -> Option<(&'static Amount, &'static Amount)> {
    let Amount::If {
        condition: Condition::Is(Objects::This, Filter::Attacking),
        then,
        otherwise,
    } = *amount
    else {
        return None;
    };
    let counts = |amount: &Amount| {
        matches!(
            amount,
            Amount::Count(Objects::All {
                zone: Zone::Battlefield,
                ..
            })
        )
    };
    let whose = |filter| matches!(filter, Filter::Whose(Players::DefendingPlayer));
    // No layer reads what the defending player owns.
    (counts(then)
        && counts(otherwise)
        && !owned_by_defender(then)
        && !asks(otherwise, whose)
        && !owned_by_defender(otherwise))
    .then_some((then, otherwise))
}

/// Whether the layers can read `amount`, one a characteristic-defining ability of the permanent
/// itself defines by [`while_attacking`], or `None` for any other amount.
pub(super) fn read(amount: &Amount, settled: Settled) -> Option<Result<(), Unapplied>> {
    let (attacking, otherwise) = while_attacking(amount)?;
    Some(
        read_as_the_layer_applies(attacking, settled)
            .and_then(|()| read_as_the_layer_applies(otherwise, settled))
            .and_then(|()| {
                // A card off the battlefield isn't attacking, so only the other count is read there.
                if read_off_the_battlefield(otherwise) {
                    Ok(())
                } else {
                    Err(Unapplied::Amount)
                }
            }),
    )
}

/// Whether `amount` counts what "defending player" owns, which no layer reads.
pub(super) fn owned_by_defender(amount: &Amount) -> bool {
    asks(amount, |filter| {
        matches!(filter, Filter::Owned(Players::DefendingPlayer))
    })
}

/// Whether `amount` has a filter that `is` accepts.
fn asks(amount: &Amount, is: impl Fn(Filter) -> bool) -> bool {
    let mut found = false;
    amount.walk(&mut |node| {
        found |= matches!(node, vellum_card::Node::Filter(filter) if is(*filter));
    });
    found
}

/// The filters of the permanents that `amount` counts, if it is two counts by whether the permanent
/// that the one with the ability is attached to is attacking: the first of what defending player
/// controls (see CR 508.5), the second of what the controller of that permanent controls. "If that
/// creature is attacking, X is the number of snow lands defending player controls. Otherwise, X is
/// the number of snow lands its controller controls."
pub fn host_attacking(amount: &Amount) -> Option<(Filter, Filter)> {
    let Amount::If {
        condition: Condition::Is(Objects::AttachedTo, Filter::Attacking),
        then:
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Battlefield,
                players: Players::DefendingPlayer,
                filter: theirs,
            }),
        otherwise:
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Battlefield,
                players: Players::ControllerOf(Objects::AttachedTo),
                filter: controlled,
            }),
    } = amount
    else {
        return None;
    };
    Some((*theirs, *controlled))
}
