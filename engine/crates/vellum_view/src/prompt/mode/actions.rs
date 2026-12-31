//! The buttons below a chooser's choices: the one that ends or pays for it, and Cancel.

use vellum_card::mana::parse_mana;
use vellum_engine::card::{ManaCost, Purpose};
use vellum_messages::Msg;
use vellum_protocol::prompt::ModeSelection;

use crate::prompt::held::labelled;
use crate::prompt::{ButtonId, PromptButton, Words};
use crate::protocol::{Candidate, mana_text};

/// The candidate that ends a chooser without another choice, which it puts below the choices. A
/// mode run ends with Pass, while a player declining an instruction or done removing counters
/// answers Done.
pub(super) fn end_of(purpose: Purpose, words: &Words) -> Option<Candidate> {
    match purpose {
        Purpose::Modes => Some(Candidate::Pass),
        Purpose::RemoveCounterKind | Purpose::AddCounterKind | Purpose::RerollStoredDice => {
            Some(Candidate::Done)
        }
        Purpose::ChooseSticker => Some(Candidate::Number {
            n: Purpose::NO_STICKER.into(),
        }),
        Purpose::OneOf
        | Purpose::Vote
        | Purpose::AdjustDie
        | Purpose::RerollDice
        | Purpose::ExchangeDie
            if !words.confirm.is_empty() =>
        {
            Some(Candidate::Done)
        }
        _ => None,
    }
}

/// Appends a spree chooser's Pay button, or the Done button of a spell choosing "one or both"
/// or "one or more", and, where the cast can be taken back, its Cancel.
pub(super) fn push_spree(
    purpose: Purpose,
    buttons: &mut Vec<PromptButton>,
    selection: Option<&ModeSelection>,
    cancellable: bool,
    words: &Words,
) {
    buttons.push(toggled_confirm(purpose, selection));
    if cancellable {
        buttons.push(labelled(
            ButtonId::Cancel,
            words.cancel.clone(),
            true,
            false,
        ));
    }
}

/// The button that answers a chooser of toggled modes: Done for a spell choosing "one or both"
/// or "one or more", else spree's Pay. Either is dimmed until a mode is picked, except where
/// the ability chooses "up to" a number and so may choose none.
pub(super) fn toggled_confirm(purpose: Purpose, selection: Option<&ModeSelection>) -> PromptButton {
    match selection {
        // Decline with no die chosen, as an optional pick of objects has.
        Some(selection)
            if purpose == Purpose::RerollStoredDice && selection.picked.iter().all(|&n| n == 0) =>
        {
            labelled(ButtonId::Confirm, Msg::prompt_decline(), true, false)
        }
        Some(selection) if selection.range || selection.budget.is_some() => labelled(
            ButtonId::Confirm,
            Msg::prompt_done(),
            selection.optional || selection.picked.iter().any(|&n| n > 0),
            true,
        ),
        _ => spree_pay(selection),
    }
}

/// A spree chooser's Pay button: the spell's cost plus each picked mode's, as Arena's "Pay
/// {1}{U}{U}" (`iRr-GeSF0lI 24:14.0`), dimmed until a mode is picked.
fn spree_pay(selection: Option<&ModeSelection>) -> PromptButton {
    let parse = |cost: &str| parse_mana(cost).unwrap_or_default();
    let (total, picked) = selection.map_or((ManaCost::default(), false), |selection| {
        let base = selection
            .spree
            .as_deref()
            .map_or_else(ManaCost::default, parse);
        let modes = (selection.options.iter().zip(&selection.picked))
            .filter(|&(_, &n)| n > 0)
            .filter_map(|(option, _)| option.additional_cost.as_deref());
        let picked = selection.picked.iter().any(|&n| n > 0);
        (
            modes.fold(base, |total, cost| total.plus(parse(cost))),
            picked,
        )
    });
    labelled(
        ButtonId::Confirm,
        Msg::prompt_pay_cost_yes(mana_text(total)),
        picked,
        true,
    )
}

/// Appends the confirm and cancel actions for a modal spell chooser, returning the candidate
/// index that `ButtonId::Confirm` answers when passing stops optional extra mode picks.
pub(super) fn push(
    buttons: &mut Vec<PromptButton>,
    pass: Option<u16>,
    cancellable: bool,
    words: &Words,
) -> Option<u16> {
    let confirm = if let Some(index) = pass {
        let label = if words.confirm.is_empty() {
            Msg::prompt_done()
        } else {
            words.confirm.clone()
        };
        buttons.push(labelled(ButtonId::Confirm, label, true, true));
        Some(index)
    } else {
        if !words.confirm.is_empty() {
            buttons.push(labelled(
                ButtonId::Confirm,
                words.confirm.clone(),
                false,
                false,
            ));
        }
        None
    };
    if cancellable {
        buttons.push(labelled(
            ButtonId::Cancel,
            words.cancel.clone(),
            true,
            false,
        ));
    }
    confirm
}
