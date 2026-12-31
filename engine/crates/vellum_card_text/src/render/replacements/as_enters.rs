//! Two replacements of one paragraph about a permanent entering, written as one sentence,
//! and the look at a hand that one of them starts with.

use super::super::Ctx;
use super::super::abilities::sentences;
use super::super::filters::Kind;
use super::super::words::with_article;
use crate::ability::Ability;
use crate::continuous::{ChosenKind, Replaced, Replacement, Rewrite};
use crate::effect::Players;
use crate::filter::Filter;

/// "As this creature enters, roll a six-sided die twice. Its base power becomes the first result and
/// its base toughness becomes the second result."
pub(super) fn enters_with_rolled_size(this: &str, sides: u8) -> Vec<String> {
    vec![
        format!("as {this} enters, roll a d{sides} twice"),
        "its base power becomes the first result and its base toughness becomes the second result"
            .to_owned(),
    ]
}

impl Ctx {
    /// "If an opponent who controls at least as many lands as you do would put a land onto the
    /// battlefield, that player instead puts that land onto the battlefield then sacrifices a land of
    /// their choice".
    pub(super) fn puts_then_sacrifices(
        &mut self,
        objects: &crate::Filter,
        players: crate::Players,
        sacrificed: crate::Filter,
    ) -> String {
        let kind = Kind::Permanent;
        let object = self.noun(*objects, kind).singular(kind);
        let sacrificed = self.noun(sacrificed, kind).singular(kind);
        format!(
            "if {} would put {} onto the battlefield, that player instead puts that {object} onto the \
             battlefield then sacrifices {} of their choice",
            self.putting_player(players),
            with_article(&object),
            with_article(&sacrificed),
        )
    }

    /// "An opponent who controls at least as many lands as you do", or "an opponent" or "a player".
    fn putting_player(&mut self, players: crate::Players) -> String {
        use crate::{Amount, Comparison, Condition, Objects, Players};
        match players {
            Players::Who(
                among,
                Condition::Compare(
                    Amount::Count(theirs),
                    Comparison::AtLeast,
                    Amount::Count(Objects::InZoneOf {
                        players: Players::ControllerOf(Objects::This),
                        ..
                    }),
                ),
            ) => {
                let who = self.putting_player(*among);
                let theirs = self.objects(**theirs);
                let theirs = theirs.trim_end_matches(" you control");
                format!("{who} who controls at least as many {theirs} as you do")
            }
            Players::EachOpponent => "an opponent".to_owned(),
            _ => "a player".to_owned(),
        }
    }

    /// "As this creature enters, roll X d6. It enters with a number of +1/+1 counters on it equal to
    /// the total of those results."
    pub(super) fn enters_with_rolled(
        &mut self,
        this: &str,
        roll: crate::ReplacementRoll,
    ) -> Vec<String> {
        let dice = self.amount(*roll.count);
        vec![
            format!("as {this} enters, roll {dice} d{}", roll.sides),
            "it enters with a number of +1/+1 counters on it equal to the total of those results"
                .to_owned(),
        ]
    }

    /// "If this land would enter, you may sacrifice an untapped Island instead. If you do, put
    /// this land onto the battlefield. If you don't, put it into its owner's graveyard."
    pub(super) fn enters_unless(
        &mut self,
        this: &str,
        cost: &crate::cost::CostPart,
        may: bool,
    ) -> Vec<String> {
        // "Exile X creature cards" is what it does as it enters, not what it does instead.
        if let Some((crate::CostAction::Exile, _)) = cost.paid_to_enter() {
            let cost = self.cost_part(*cost).unwrap_or_default();
            return vec![
                format!("as {this} enters, {cost}"),
                format!(
                    "if you can't, put {this} into its owner's graveyard instead of onto the battlefield"
                ),
            ];
        }
        let may = if may { "you may " } else { "" };
        let cost = self.cost_part(*cost).unwrap_or_default();
        vec![
            format!("if {this} would enter, {may}{cost} instead"),
            format!("if you do, put {this} onto the battlefield"),
            "if you don't, put it into its owner's graveyard".to_owned(),
        ]
    }

    /// "If this land would enter, instead sacrifice each other permanent named [this] you
    /// control, then put this land onto the battlefield."
    pub(super) fn sacrifice_all_first(&mut self, this: &str, of: Filter) -> Vec<String> {
        let each = self.noun(of, Kind::Permanent).singular(Kind::Permanent);
        vec![format!(
            "if {this} would enter, instead sacrifice each other {each} you control, then put \
             {this} onto the battlefield"
        )]
    }

    /// "This creature enters with N +1/+1 counters on it", or "with a +1/+1 counter on it for
    /// each instant and sorcery card exiled with it", where the count follows "on it".
    /// "This creature enters tapped with a stun counter on it": an "enters tapped" replacement
    /// and, in the same paragraph after it, an "enters with counters" one
    /// ([`crate::phrases::enters_tapped_with_counters`]).
    pub(in crate::render) fn enters_tapped_with_counters(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        let (
            Some(Replacement {
                rewrite: Rewrite::EntersTapped,
                ..
            }),
            Some(Replacement {
                rewrite: Rewrite::EntersWithCounters(kind, n),
                ..
            }),
        ) = (before.replacement(), ability.replacement())
        else {
            return None;
        };
        let this = self.this.clone();
        let text = self.enters_with_counters(&this, *kind, **n);
        let text = text.replacen(" enters with ", " enters tapped with ", 1);
        Some(sentences(&[text]))
    }

    /// "If you control five or more untapped lands, this creature enters with two +1/+1
    /// counters and a lifelink counter on it": two "enters with counters" replacements of one
    /// paragraph with the same condition.
    pub(in crate::render) fn two_counters_under_one_condition(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        let counters = |a: &Ability| {
            matches!(
                a.replacement(),
                Some(Replacement {
                    rewrite: Rewrite::EntersWithCounters(..),
                    ..
                })
            )
        };
        if !counters(before)
            || !counters(ability)
            || before.condition().is_none()
            || before.condition() != ability.condition()
        {
            return None;
        }
        let first = self.paragraph(before);
        let second = self.paragraph(ability);
        // "If this creature was kicked, it enters with two +1/+1 counters and a trample
        // counter on it."
        if first.starts_with("If ") {
            let first = first.strip_suffix(" on it.")?;
            let (_, more) = second.split_once(" enters with ")?;
            return Some(format!("{first} and {more}"));
        }
        let (first, condition) = first.strip_suffix('.')?.split_once(" if ")?;
        let (second, _) = second.strip_suffix('.')?.split_once(" if ")?;
        let first = first.strip_suffix(" on it")?;
        let (_, more) = second.split_once(" enters with ")?;
        let first = match first.strip_prefix("This ") {
            Some(rest) => format!("this {rest}"),
            None => first.to_owned(),
        };
        Some(format!("If {condition}, {first} and {more}."))
    }

    /// "As this Equipment becomes attached to a creature, choose a creature card name", or "choose a
    /// creature type" ([`Replaced::ThisAttaches`]).
    pub(super) fn as_attached(
        &mut self,
        this: &str,
        to: Filter,
        kind: ChosenKind,
        among: Option<&Filter>,
    ) -> Vec<String> {
        let to = self.noun(to, Kind::Permanent).indefinite(Kind::Permanent);
        let what = match among {
            Some(among) => self.card_name_among(among),
            None => super::super::chosen::kind(kind),
        };
        vec![format!("as {this} becomes attached to {to}, choose {what}")]
    }

    /// "Look at an opponent's hand", of one player of several.
    pub(super) fn look_at_hand(&mut self, players: Players) -> String {
        let whose = if players == Players::EachOpponent {
            "an opponent's".to_owned()
        } else {
            self.possessive(players).clone()
        };
        format!("look at {whose} hand")
    }

    /// "As this creature enters, each opponent reveals their hand. You choose the name of a nonland
    /// card revealed this way."
    pub(super) fn name_from_hands(
        &mut self,
        this: &str,
        players: Players,
        among: Filter,
    ) -> Vec<String> {
        let kind = Kind::Card(None);
        let card = self.noun(among, kind).indefinite(kind);
        vec![
            format!(
                "as {this} enters, {} reveals their hand",
                self.player(players)
            ),
            format!("you choose the name of {card} revealed this way"),
        ]
    }

    /// "As this creature enters, look at an opponent's hand, then choose a card type other
    /// than creature": a look at a hand and, in the same paragraph after it, a choice, both as
    /// the permanent enters.
    pub(in crate::render) fn looks_then_chooses(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        let (Rewrite::LookAtHand(_), Rewrite::Choose(..)) = (
            before.replacement()?.rewrite,
            ability.replacement()?.rewrite,
        ) else {
            return None;
        };
        let look = self.replacement(before).pop()?;
        let choose = self.replacement(ability).pop()?;
        let choose = choose.strip_prefix(&format!("as {} enters, ", self.this))?;
        // Sorcerous Spyglass says "any card name" after a look.
        let choose = choose.replace("choose a card name", "choose any card name");
        Some(sentences(&[format!("{look}, then {choose}")]))
    }

    /// "As this land enters, choose a basic land type. Then you may pay 2 life. If you don't, it
    /// enters tapped.": a choice as the permanent enters and, in the same paragraph after it, an
    /// "enters tapped unless you pay life" replacement.
    /// "As this artifact enters, choose an opponent and a card name": two values chosen as the
    /// permanent enters, or as it becomes attached to a creature, in one sentence.
    pub(in crate::render) fn chooses_two(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        if !choose_together(before, ability) {
            return None;
        }
        let first = self.replacement(before).pop()?;
        let second = self.replacement(ability).pop()?;
        let (_, second) = second.split_once(", choose ")?;
        Some(sentences(&[format!("{first} and {second}")]))
    }
    pub(in crate::render) fn chooses_then_may_pay_life(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        let (
            Some(Replacement {
                rewrite: Rewrite::Choose(..),
                ..
            }),
            Some(Replacement {
                rewrite: Rewrite::EntersTappedUnlessPayLife(n),
                ..
            }),
        ) = (before.replacement(), ability.replacement())
        else {
            return None;
        };
        let choose = self.paragraph(before);
        Some(format!(
            "{choose} Then you may pay {n} life. If you don't, it enters tapped."
        ))
    }

    /// The two sentences of a land that enters tapped unless a card is revealed from its
    /// controller's hand.
    pub(super) fn reveal_clauses(&mut self, this: &str, rewrite: Rewrite) -> Vec<String> {
        let (filter, or_control) = match rewrite {
            Rewrite::EntersTappedUnlessRevealOrControl(filter) => (filter, true),
            Rewrite::EntersTappedUnlessReveal(filter) => (filter, false),
            _ => return Vec::new(),
        };
        let kind = Kind::Card(None);
        let card = self.noun(*filter, kind).indefinite(kind);
        let second = if or_control {
            let held = self.controlled(1, *filter);
            format!(
                "{this} enters tapped unless you revealed {card} this way or you control {held}"
            )
        } else {
            format!("if you don't, {this} enters tapped")
        };
        vec![
            format!("as {this} enters, you may reveal {card} from your hand"),
            second,
        ]
    }
}

/// Whether `ability` has its permanent choose a value as it enters ([`Rewrite::Choose`]).
fn chooses_as_enters(ability: &Ability) -> bool {
    matches!(
        ability.replacement(),
        Some(Replacement {
            replaces: Replaced::ThisEnters,
            rewrite: Rewrite::Choose(..),
        })
    )
}

/// Whether two abilities each have their permanent choose a value at one event, as it enters or as
/// it becomes attached to a creature ([`Rewrite::Choose`]).
pub(in crate::render) fn choose_together(before: &Ability, ability: &Ability) -> bool {
    let as_attached = |ability: &Ability| {
        matches!(
            ability.replacement(),
            Some(Replacement {
                replaces: Replaced::ThisAttaches(_),
                rewrite: Rewrite::Choose(..),
            })
        )
    };
    (chooses_as_enters(before) && chooses_as_enters(ability))
        || (as_attached(before) && as_attached(ability))
}
