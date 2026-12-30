//! Where a paragraph says what X is, and whether a triggered ability happens only once.

use crate::ability::{Ability, Behavior};
use crate::effect::{Amount, Effect, Objects};
use crate::render::Ctx;
use crate::render::filters::Kind;
use crate::trigger::{Subject, TriggerEvent};

impl Ctx {
    /// `text` with "up to X target creatures" for the "up to that many" of a "whenever this creature
    /// mutates" ability that says what X is ([`crate::Ability::where_x`]): the number that the
    /// trigger carries is how often the creature has mutated. So too of "whenever one or more
    /// nonland cards are milled", whose number is how many were.
    pub(super) fn targets_up_to_x(&mut self, ability: &Ability, text: String) -> String {
        let counts =
            ability.says_where_x() && ability.targets().iter().any(|target| target.up_to_carried);
        let Some(trigger) = ability.trigger().filter(|_| counts) else {
            return text;
        };
        self.x_is = Some(if trigger.event == TriggerEvent::Mutates {
            self.amount(Amount::TimesMutated(Objects::This))
        } else if trigger.is_of_milled_cards()
            && let Subject::A(filter) = trigger.subject
        {
            let kind = Kind::Card(None);
            let cards = self.noun(filter, kind).phrase_joined(kind, true, "and/or");
            format!("the number of {cards} milled this way")
        } else {
            return text;
        });
        text.replacen("up to that many ", "up to X ", 1)
    }
}

/// `text` with ", where X is `x`" after the first clause that says X: before the ", then"
/// that follows it, else at the end of its sentence. Where what comes after ", then" says X too, the
/// end of the sentence explains both: "draw X cards, then mill X cards, where X is ...".
pub(super) fn saying_x(text: &str, x: &str) -> String {
    let said = text
        .match_indices('X')
        .map(|(at, _)| at)
        .find(|&at| !text[at + 1..].starts_with(|c: char| c.is_alphabetic()));
    let Some(end) = said.and_then(|at| {
        let rest = &text[at..];
        let stop = rest.find('.');
        let then = rest
            .find(", then ")
            .filter(|&then| !rest[then..stop.unwrap_or(rest.len()).max(then)].contains(" X "));
        [stop, then].into_iter().flatten().min().map(|end| at + end)
    }) else {
        return text.to_owned();
    };
    // "Creatures you control get +X/+X and gain trample, where X is ... until end of turn": two
    // changes that both say X name it before they say how long they last.
    let said = &text[..end];
    if let Some(changes) = said.strip_suffix(" until end of turn")
        && (changes.contains(" and gains ") || changes.contains(" and gain "))
        // "Up to X target creatures ... until end of turn, where X is": X counts the targets.
        && !changes.contains("p to X target ")
    {
        return format!(
            "{changes}, where X is {x} until end of turn{}",
            &text[end..]
        );
    }
    format!("{said}, where X is {x}{}", &text[end..])
}

/// Whether the whole of what an ability does begins by returning its own card, as "you may
/// return this card from your graveyard to your hand" does.
pub(super) fn returns_itself(body: Behavior) -> bool {
    let Behavior::Data(mut effect) = body else {
        return false;
    };
    loop {
        match effect {
            Effect::Sequence([first, ..]) => effect = first,
            Effect::May { effect: inner, .. } => effect = inner,
            _ => break,
        }
    }
    matches!(
        effect,
        Effect::ReturnToHand(Objects::This)
            | Effect::ReturnToBattlefield { .. }
            | Effect::Choice(crate::ChoiceEffect::ReturnEitherFace(_))
    )
}

/// Whether the first thing a triggered ability does takes its source off the battlefield or
/// turns it over, so that the ability doesn't trigger again.
pub(in crate::render) fn removes_its_source(body: Behavior) -> bool {
    let Behavior::Data(mut effect) = body else {
        return false;
    };
    while let Effect::Sequence([first, ..]) = effect {
        effect = first;
    }
    matches!(
        effect,
        Effect::Sacrifice(Objects::This)
            | Effect::ReturnToHand(Objects::This)
            | Effect::Transform(Objects::This)
            | Effect::Keyword(vellum_card::KeywordEffect::Convert(Objects::This))
            | Effect::PutIntoLibrary {
                objects: Objects::This,
                ..
            }
            | Effect::Destroy {
                objects: Objects::AttachedTo,
                ..
            }
    )
}

/// The keyword written before an activated ability's cost, as "Channel — {1}: ...".
pub(super) fn keyword_prefix(ability: &Ability) -> &'static str {
    if ability.is_channel() {
        "Channel — "
    } else if ability.is_forecast() {
        "Forecast — "
    } else {
        limit_keyword(ability.limit())
    }
}

/// The keyword an activation limit is written with before the cost, as "Boast — {1}: ...".
pub(super) fn limit_keyword(limit: crate::Limit) -> &'static str {
    match limit {
        crate::Limit::Boast => "Boast — ",
        crate::Limit::Exhaust => "Exhaust — ",
        crate::Limit::PowerUp => "Power-up — ",
        crate::Limit::None
        | crate::Limit::Once
        | crate::Limit::OnceEachTurn
        | crate::Limit::FirstTimeEachTurn
        | crate::Limit::TwiceEachTurn
        | crate::Limit::ThriceEachTurn
        | crate::Limit::EachTurnUpToAmount
        | crate::Limit::DoOnceEachTurn => "",
    }
}

/// The sentences of a mana ability whose mana goes to a chosen player: "That player adds one
/// mana of any color they choose." names that player and whose choice the color is.
/// `of_choice` says "A player of your choice adds {C}." instead
/// ([`crate::Wording::says_player_of_your_choice`]).
pub(super) fn for_chosen_player(said: &str, of_choice: bool) -> String {
    if of_choice && let Some((_, adds)) = said.split_once("The chosen player") {
        return format!("A player of your choice{adds}");
    }
    said.replace("The chosen player", "That player")
        .replace("any color.", "any color they choose.")
}

/// A mana ability whose player names the color before anyone may pay to stop its mana: "Choose a
/// color. Add one mana of that color unless any player pays {1}."
pub(super) fn of_color_chosen_first(said: &str) -> String {
    if !said.contains(" of any color") {
        return said.to_owned();
    }
    format!(
        "Choose a color. {}",
        said.replacen("of any color", "of that color", 1)
    )
}
