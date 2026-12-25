//! The template of a replacement effect's clauses ([`Replacement`]), such as "this land
//! enters tapped".

mod others_enter;

use super::Ctx;
use super::filters::{Kind, zone_name};
use super::words::{number, with_article};
use crate::ability::Ability;
use crate::characteristics::{Subtype, Supertypes};
use crate::continuous::{ChosenKind, Replaced, Replacement, Rewrite};
use crate::cost::CastingKind;
use crate::counter::CounterKind;
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

mod counters;
mod happening;
pub(super) use happening::replacement_destination;
use happening::{card_type_among, shuffled_instead};

/// Whether `filter` asks for a basic land type
/// ([CR 305.6](https://yawgatog.com/resources/magic-rules/#R3056)): "The basic land types are
/// Plains, Island, Swamp, Mountain, and Forest."
fn is_basic_land(filter: Filter) -> bool {
    [
        Subtype::Plains,
        Subtype::Island,
        Subtype::Swamp,
        Subtype::Mountain,
        Subtype::Forest,
    ]
    .iter()
    .any(|&kind| filter == Filter::Subtype(kind))
}

impl Ctx {
    /// What "enters tapped unless you control" asks for. Oracle text says "other" of a count
    /// of two or more and "a" of one: "three or more other Islands", "an Island". It leaves
    /// "other" out of "two or more basic lands": the entering land is never one of them.
    fn controlled(&mut self, n: u8, filter: Filter) -> String {
        let kind = Kind::Permanent;
        let noun = self.noun(filter, kind);
        if let (1, Filter::AnyOf(each)) = (n, filter)
            && each.iter().all(|&one| is_basic_land(one))
        {
            // "Unless you control a Plains or an Island": each kind takes its article.
            let each: Vec<String> = each
                .iter()
                .map(|&one| with_article(&self.noun(one, kind).singular(kind)))
                .collect();
            return super::words::list(&each, "or");
        }
        let basic = matches!(filter, Filter::All(parts)
            if parts.contains(&Filter::Supertypes(Supertypes::BASIC)));
        if n == 1 {
            with_article(&noun.singular(kind))
        } else {
            let other = if basic { "" } else { "other " };
            format!("{} or more {other}{}", number(n), noun.plural(kind))
        }
    }

    /// A replacement effect's clauses, such as "this land enters tapped" or "if you would
    /// draw a card while your library has no cards in it, you win the game instead"
    /// ([CR 614.1](https://yawgatog.com/resources/magic-rules/#R6141)).
    #[allow(
        clippy::too_many_lines,
        reason = "one exhaustive match, an arm per pair of event and rewrite"
    )]
    pub(super) fn replacement(&mut self, ability: &Ability) -> Vec<String> {
        let this = self.this.clone();
        let &Replacement { replaces, rewrite } =
            ability.replacement().unwrap_or(&Replacement::NONE);
        let mut clauses = match (replaces, rewrite) {
            (Replaced::Enters { objects, .. }, Rewrite::EntersTapped) => {
                let kind = Kind::Permanent;
                vec![format!(
                    "{} enter tapped",
                    self.noun(*objects, kind).every(kind, true)
                )]
            }
            (_, Rewrite::EntersTapped) => vec![format!("{this} enters tapped")],
            (
                Replaced::Mill(_)
                | Replaced::GainLife(_)
                | Replaced::LoseLife(_)
                | Replaced::CoinFlips { .. },
                Rewrite::Plus(_) | Rewrite::Multiply(_) | Rewrite::WinFlips,
            )
            | (Replaced::Tokens { .. }, Rewrite::PlusToken(_))
            | (Replaced::Tokens { of: Some(_), .. }, Rewrite::Multiply(_))
            | (Replaced::Enters { .. }, Rewrite::EntersUntapped) => {
                vec![self.replaced_happening(replaces, rewrite)]
            }
            (_, Rewrite::EntersPrepared) => vec![format!("{this} enters prepared")],
            (_, Rewrite::BecomesDay) => vec![format!(
                "if it's neither day nor night, it becomes day as {this} enters"
            )],
            (_, Rewrite::Sunburst) => vec![self.sunburst_clause(&this)],
            (
                _,
                Rewrite::ForEach {
                    action: crate::EntryAction::Sacrifice,
                    per,
                    filter,
                },
            ) => self.devour_clauses(&this, per, filter),
            (
                _,
                Rewrite::ForEach {
                    action: crate::EntryAction::RevealFromHand,
                    per,
                    ..
                },
            ) => self.entry_choice_clauses(&this, crate::ability::EntryKeyword::Amplify, per),
            (
                _,
                Rewrite::ForEach {
                    action: crate::EntryAction::ExileFromGraveyard,
                    per,
                    filter,
                },
            ) => self.exiled_as_it_enters(&this, per, *filter),
            (_, Rewrite::Tribute(n)) => {
                self.entry_choice_clauses(&this, crate::ability::EntryKeyword::Tribute, n)
            }
            (_, Rewrite::MayAddCounter { kind, otherwise }) => {
                super::abilities::may_add_counter_clauses(&this, kind, otherwise)
            }
            (_, Rewrite::EntersTappedUnlessFewLands(n)) => vec![format!(
                "{this} enters tapped unless you control {} or fewer other lands",
                number(n)
            )],
            (_, Rewrite::EntersTappedUnlessYouControl(n, filter)) => {
                vec![format!(
                    "{this} enters tapped unless you control {}",
                    self.controlled(n, *filter)
                )]
            }
            (Replaced::Tokens { .. }, Rewrite::MayCreateCopiesOf(of)) => {
                let what = self.objects(of);
                vec![format!(
                    "the first time you would create one or more tokens each turn, you may \
                     instead create that many tokens that are copies of {what}"
                )]
            }
            (Replaced::Enters { objects, .. }, Rewrite::EntersWithCounters(kind, n)) => {
                vec![self.others_enter_with_counters(*objects, kind, *n)]
            }
            (_, Rewrite::EntersWithCounters(kind, n)) => {
                vec![self.enters_with_counters(&this, kind, *n)]
            }
            (_, Rewrite::EntersTappedUnlessPayLife(n)) => vec![
                format!("as {this} enters, you may pay {n} life"),
                "if you don't, it enters tapped".to_owned(),
            ],
            (Replaced::ThisTransforms, rewrite) => self.as_transforms(&this, rewrite, ability),
            (_, Rewrite::Choose(ChosenKind::Anchor, _)) => {
                let words = self.face.map_or(&[][..], |face| face.anchors);
                vec![super::chosen::anchors(&this, words)]
            }
            (_, Rewrite::Choose(kind, None)) => vec![super::chosen::as_enters(&this, kind)],
            (Replaced::ThisEnters, Rewrite::Also) => {
                let mut clauses = self.body(ability.body());
                super::clauses::prefix(&mut clauses, &format!("as {this} enters, "));
                clauses
            }
            (_, Rewrite::LookAtHand(players)) => {
                vec![format!("as {this} enters, {}", self.look_at_hand(players))]
            }
            // "As this creature enters, choose a card type other than creature".
            (_, Rewrite::Choose(ChosenKind::CardType, Some(among))) => {
                vec![format!(
                    "as {this} enters, choose {}",
                    card_type_among(among)
                )]
            }
            // "As this creature enters, choose a nonland card name", as Meddling Mage says.
            (_, Rewrite::Choose(_, Some(among))) => {
                let kind = Kind::Card(None);
                let what = self.noun(*among, kind).indefinite(kind);
                vec![format!("as {this} enters, choose {what} name")]
            }
            (_, Rewrite::EntersUnless { cost, may }) => self.enters_unless(&this, cost, may),
            (
                _,
                Rewrite::EnterAsCopy {
                    of,
                    zone,
                    tapped,
                    except,
                    when_you_do,
                    duration,
                },
            ) => {
                let mut clauses = vec![self.enter_as_copy(*of, zone, tapped, except, duration)];
                if let Some(linked) = when_you_do {
                    clauses.extend(self.reflexive_after(None, linked, true));
                }
                clauses
            }
            (_, Rewrite::EntersAsForm(forms)) => vec![self.enters_as_form(forms)],
            (Replaced::PutInto(&objects, zone), Rewrite::ToZone(instead)) => {
                vec![self.replaced_put_into(objects, zone, instead, None)]
            }
            (Replaced::PutInto(&objects, zone), Rewrite::ToZoneWithCounter(instead, kind)) => {
                vec![self.replaced_put_into(objects, zone, instead, Some(kind))]
            }
            (Replaced::Dies(&objects), Rewrite::ExileLinked) => {
                vec![self.exiled_dying(objects, ability)]
            }
            (Replaced::ThisPutInto(zone), Rewrite::RevealAndShuffleIntoLibrary) => {
                vec![shuffled_instead(&this, zone)]
            }
            (Replaced::DiscardedByOpponent, Rewrite::ToZone(Zone::Battlefield)) => vec![format!(
                "if a spell or ability an opponent controls causes you to discard {this}, put \
                 it onto the battlefield instead of putting it into your graveyard"
            )],
            (Replaced::Enters { objects, not_cast }, Rewrite::ToZone(instead)) => {
                vec![self.replaced_enter(*objects, not_cast, instead)]
            }
            (Replaced::Draw(players, draws), Rewrite::Instead) => {
                return self.replaced_draw(ability, players, draws);
            }
            (Replaced::DrawOfAny(players), Rewrite::Plus(n)) => {
                return vec![self.replaced_draw_count(ability, players, n)];
            }
            (Replaced::BeginTurn, Rewrite::MaySkipTurnToUntap) => vec![format!(
                "if you would begin your turn while {this} is tapped, you may skip that turn instead. If you do, untap {this}"
            )],
            (Replaced::Damage(matching), Rewrite::Multiply(n)) => {
                vec![self.replaced_damage(*matching, super::prevention::Dealt::Times(n))]
            }
            (Replaced::Damage(matching), Rewrite::Plus(n)) => {
                vec![self.replaced_damage(*matching, super::prevention::Dealt::Plus(n))]
            }
            (Replaced::Damage(matching), Rewrite::PlusAmount(amount)) => {
                vec![self.replaced_damage(*matching, super::prevention::Dealt::PlusAmount(*amount))]
            }
            (Replaced::Damage(matching), Rewrite::AtLeast(amount)) => {
                vec![self.replaced_damage(*matching, super::prevention::Dealt::AtLeast(*amount))]
            }
            (Replaced::Damage(matching), Rewrite::PreventAll) => vec![self.prevented(*matching)],
            (Replaced::Damage(matching), Rewrite::PreventAndMill(players)) => {
                vec![self.prevented_to_mill(*matching, players)]
            }
            (Replaced::DamageTo(players), Rewrite::PreventAll) => {
                vec![self.prevented_to(players)]
            }
            (Replaced::DamageToThis, Rewrite::PreventAndAddCounters(kind)) => {
                let name = kind.name();
                vec![format!(
                    "if damage would be dealt to {this}, prevent that damage and put that many \
                     {name} counters on it"
                )]
            }
            (Replaced::Damage(matching), Rewrite::DealtTo(objects)) => {
                vec![self.redirected_damage(*matching, objects)]
            }
            (Replaced::DamageTo(players), Rewrite::DealtTo(objects)) => {
                let whom = self.player(players);
                let instead = self.objects(objects);
                vec![format!(
                    "all damage that would be dealt to {whom} is dealt to {instead} instead"
                )]
            }
            (
                Replaced::Tokens { .. } | Replaced::Counters { .. },
                Rewrite::Multiply(_) | Rewrite::Plus(_),
            ) => vec![self.replaced_number(replaces, Count::of(rewrite))],
            (
                Replaced::None
                | Replaced::ThisEnters
                | Replaced::Draw(..)
                | Replaced::DrawOfAny(_)
                | Replaced::PutInto(..)
                | Replaced::Dies(_)
                | Replaced::Enters { .. }
                | Replaced::Discarded
                | Replaced::DiscardedByOpponent
                | Replaced::ThisPutInto(_)
                | Replaced::BeginTurn
                | Replaced::Damage(_)
                | Replaced::DamageTo(_)
                | Replaced::DamageToThis
                | Replaced::Tokens { .. }
                | Replaced::Mill(_)
                | Replaced::GainLife(_)
                | Replaced::LoseLife(_)
                | Replaced::CoinFlips { .. }
                | Replaced::Counters { .. },
                Rewrite::None
                | Rewrite::ToZone(_)
                | Rewrite::ToZoneWithCounter(..)
                | Rewrite::ExileLinked
                | Rewrite::MaySkipTurnToUntap
                | Rewrite::Instead
                | Rewrite::Also
                | Rewrite::Dredge(_)
                | Rewrite::Multiply(_)
                | Rewrite::PlusAmount(_)
                | Rewrite::AtLeast(_)
                | Rewrite::Plus(_)
                | Rewrite::PlusToken(_)
                | Rewrite::EntersUntapped
                | Rewrite::WinFlips
                | Rewrite::Madness
                | Rewrite::DealtTo(_)
                | Rewrite::PreventAll
                | Rewrite::PreventAndAddCounters(_)
                | Rewrite::PreventAndMill(_)
                | Rewrite::RevealAndShuffleIntoLibrary
                | Rewrite::MayCreateCopiesOf(_),
            ) => self.body(ability.body()),
        };
        if let Some(&condition) = ability.condition() {
            // "This land enters tapped unless it's your first, second, or third turn of the
            // game."
            if rewrite == Rewrite::EntersTapped
                && condition == crate::Condition::NOT_IN_YOUR_FIRST_THREE_TURNS
            {
                if let Some(first) = clauses.first_mut() {
                    first.push_str(" unless it's your first, second, or third turn of the game");
                }
                return clauses;
            }
            // "As long as a permanent left the battlefield under your control this turn, if a source
            // you control would deal noncombat damage": revolt's condition stands before the "if".
            if matches!(replaces, Replaced::Damage(_))
                && ability.designation() == crate::ability::Designation::Revolt
            {
                let condition = self.condition(condition);
                if let Some(first) = clauses.first_mut() {
                    *first = format!("as long as {condition}, {first}");
                }
                return clauses;
            }
            if let Some(first) = clauses.first_mut()
                && let Some(clause) = self.worded_after(replaces, rewrite, condition, first)
            {
                *first = clause;
                return clauses;
            }
            let condition = self.condition(condition);
            if let Some(first) = clauses.first_mut() {
                *first = format!("if {condition}, {first}");
            }
        }
        clauses
    }

    /// The wordings of a condition on how this permanent enters that do not lead with "if":
    /// "enters tapped unless a player has 13 or less life", "escapes with a +1/+1 counter
    /// on it", "enters with a +1/+1 counter on it if you attacked this turn", and "If this
    /// creature was kicked, it enters with ...". `None` for every other shape.
    fn worded_after(
        &mut self,
        replaces: Replaced,
        rewrite: Rewrite,
        condition: crate::Condition,
        first: &str,
    ) -> Option<String> {
        // "If a source you control would deal noncombat damage to a permanent or player while
        // there are four or more card types among cards in your graveyard, it deals double
        // that damage instead."
        // A prevention says "it deals" nowhere, so it keeps the leading "if".
        if matches!(replaces, Replaced::Damage(_))
            && matches!(condition, crate::Condition::Compare(..))
            && first.contains(", it deals ")
        {
            let condition = self.condition(condition);
            return Some(first.replacen(
                ", it deals ",
                &format!(" while {condition}, it deals "),
                1,
            ));
        }
        if replaces != Replaced::ThisEnters {
            return None;
        }
        match (rewrite, condition) {
            (Rewrite::EntersTapped, crate::Condition::Not(&inner))
                if matches!(inner, crate::Condition::Compare(..)) =>
            {
                Some(format!("{first} unless {}", self.condition(inner)))
            }
            (Rewrite::EntersWithCounters(..), crate::Condition::Paid(CastingKind::Escape)) => {
                Some(first.replacen(" enters with ", " escapes with ", 1))
            }
            (Rewrite::EntersWithCounters(..), crate::Condition::Paid(_)) => {
                let test = self.condition(condition);
                let first = first.replacen(&self.this, "it", 1);
                Some(format!("if {test}, {first}"))
            }
            (Rewrite::EntersWithCounters(..), _) => {
                Some(format!("{first} if {}", self.condition(condition)))
            }
            _ => None,
        }
    }

    /// "If this land would enter, you may sacrifice an untapped Island instead. If you do, put
    /// this land onto the battlefield. If you don't, put it into its owner's graveyard."
    fn enters_unless(
        &mut self,
        this: &str,
        cost: &crate::cost::CostPart,
        may: bool,
    ) -> Vec<String> {
        let may = if may { "you may " } else { "" };
        let cost = self.cost_part(*cost).unwrap_or_default();
        vec![
            format!("if {this} would enter, {may}{cost} instead"),
            format!("if you do, put {this} onto the battlefield"),
            "if you don't, put it into its owner's graveyard".to_owned(),
        ]
    }

    /// "If [objects] would be put into [zone] from anywhere, [instead]."
    pub(super) fn replaced_put_into(
        &mut self,
        objects: Filter,
        zone: Zone,
        instead: Zone,
        counter: Option<CounterKind>,
    ) -> String {
        // A card (not a token) owned by an opponent is put into "an opponent's graveyard", as the Leylines say.
        let opponents_graveyard = zone == Zone::Graveyard
            && matches!(
                objects,
                Filter::Owned(&Players::EachOpponent)
                    | Filter::All(
                        &[
                            Filter::Owned(&Players::EachOpponent),
                            Filter::Not(&Filter::Token)
                        ] | &[
                            Filter::Not(&Filter::Token),
                            Filter::Owned(&Players::EachOpponent)
                        ]
                    )
            );
        // "If a card you didn't control would be put into an opponent's graveyard" (Valgavoth,
        // Terror Eater).
        let not_controlled = zone == Zone::Graveyard
            && matches!(
                objects,
                Filter::All(&[
                    Filter::Owned(&Players::EachOpponent),
                    Filter::Not(&Filter::Token),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ])
            );
        // "If a card or token would be put into your graveyard from anywhere": a graveyard holds
        // what its player owns, so the owner says whose it is (Hades, Sorcerer of Eld).
        let your_graveyard = zone == Zone::Graveyard && objects == Filter::Owned(&Players::You);
        // "If a card would be put into your graveyard from anywhere": a card, so not a token.
        let your_card = zone == Zone::Graveyard
            && matches!(
                objects,
                Filter::All(
                    &[Filter::Owned(&Players::You), Filter::Not(&Filter::Token)]
                        | &[Filter::Not(&Filter::Token), Filter::Owned(&Players::You)]
                )
            );
        // "If a permanent would be put into a graveyard, exile it instead": the filter is the
        // battlefield, so the move is from there and Oracle text does not say "from anywhere"
        // (Samurai of the Pale Curtain).
        if counter.is_none()
            && let Some(clause) = self.battlefield_put_into(objects, zone, instead)
        {
            return clause;
        }
        let from_battlefield = objects == Filter::InZone(Zone::Battlefield);
        // The face's own move: "If Luminous Phantom would be put into a graveyard from anywhere,
        // exile it instead." Its filter is its own name, which Oracle says as the card's name.
        let this_card = matches!(objects, Filter::Named(name) if name == self.name);
        let what = if from_battlefield {
            "a permanent".to_owned()
        } else if this_card {
            self.this.clone()
        } else if objects == Filter::Any || your_graveyard {
            "a card or token".to_owned()
        } else if opponents_graveyard || your_card {
            "a card".to_owned()
        } else if not_controlled {
            "a card you didn't control".to_owned()
        } else {
            let kind = Kind::Card(None);
            with_article(&self.noun(objects, kind).singular(kind))
        };
        let place = match zone {
            Zone::Graveyard if opponents_graveyard || not_controlled => {
                "an opponent's graveyard".to_owned()
            }
            Zone::Graveyard if your_graveyard || your_card => "your graveyard".to_owned(),
            Zone::Exile => "exile".to_owned(),
            zone @ (Zone::Library
            | Zone::Hand
            | Zone::Battlefield
            | Zone::Graveyard
            | Zone::Stack
            | Zone::Nowhere
            | Zone::Merged
            | Zone::Command) => with_article(zone_name(zone)),
        };
        let instead = match (instead, counter) {
            (Zone::Exile, Some(kind)) => {
                let counter = with_article(&format!("{} counter", kind.name()));
                format!("instead exile it with {counter} on it")
            }
            (zone, _) => replacement_destination(zone),
        };
        let from = if from_battlefield {
            ""
        } else {
            " from anywhere"
        };
        format!("if {what} would be put into {place}{from}, {instead}")
    }

    /// A replacement of how many tokens are created or counters are put.
    pub(super) fn replaced_number(&mut self, replaces: Replaced, count: Count) -> String {
        match replaces {
            Replaced::Tokens { players, .. } => self.replaced_tokens(players, count),
            Replaced::Counters {
                objects,
                kind,
                only_effects,
                by,
                players,
            } => self.replaced_counters(objects, kind, only_effects, [by, players], count),
            Replaced::None
            | Replaced::ThisEnters
            | Replaced::ThisTransforms
            | Replaced::Draw(..)
            | Replaced::DrawOfAny(_)
            | Replaced::PutInto(..)
            | Replaced::Dies(_)
            | Replaced::Enters { .. }
            | Replaced::Discarded
            | Replaced::DiscardedByOpponent
            | Replaced::ThisPutInto(_)
            | Replaced::BeginTurn
            | Replaced::Damage(_)
            | Replaced::DamageTo(_)
            | Replaced::Mill(_)
            | Replaced::GainLife(_)
            | Replaced::LoseLife(_)
            | Replaced::CoinFlips { .. }
            | Replaced::DamageToThis => String::new(),
        }
    }

    /// "If an effect would create one or more tokens under [players'] control, it creates
    /// [count] instead."
    fn replaced_tokens(&mut self, players: Players, count: Count) -> String {
        let under = match players {
            Players::You => "your".to_owned(),
            Players::EachOpponent => "an opponent's".to_owned(),
            Players::EachPlayer => "a player's".to_owned(),
            players @ (Players::Target(_)
            | Players::ControllerOf(_)
            | Players::OwnerOf(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::Unable
            | Players::Unpaid
            | Players::DealtCombatDamageByThisThisTurn
            | Players::OpponentsWhoAttackedYou
            | Players::EachOther(_)) => format!("{}'s", self.player(players)),
        };
        let many = match count {
            Count::Multiply(2) => "twice that many of those tokens".to_owned(),
            Count::Multiply(n) => format!("{} times that many of those tokens", number(n)),
            Count::Plus(1) => "those tokens plus an additional token".to_owned(),
            Count::Plus(n) => format!("that many tokens plus {}", number(n)),
        };
        format!(
            "if an effect would create one or more tokens under {under} control, it creates {many} \
             instead"
        )
    }

    /// "This creature enters with N +1/+1 counters on it", or "with a +1/+1 counter on it for
    /// each instant and sorcery card exiled with it", where the count follows "on it".
    /// "This creature enters tapped with a stun counter on it": an "enters tapped" replacement
    /// and, in the same paragraph after it, an "enters with counters" one
    /// ([`crate::phrases::enters_tapped_with_counters`]).
    pub(super) fn enters_tapped_with_counters(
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
        Some(super::abilities::sentences(&[text]))
    }

    /// "If you control five or more untapped lands, this creature enters with two +1/+1
    /// counters and a lifelink counter on it": two "enters with counters" replacements of one
    /// paragraph with the same condition.
    pub(super) fn two_counters_under_one_condition(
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

    /// "Look at an opponent's hand", of one player of several.
    fn look_at_hand(&mut self, players: Players) -> String {
        let whose = if players == Players::EachOpponent {
            "an opponent's".to_owned()
        } else {
            self.possessive(players).clone()
        };
        format!("look at {whose} hand")
    }

    /// "As this creature enters, look at an opponent's hand, then choose a card type other
    /// than creature": a look at a hand and, in the same paragraph after it, a choice, both as
    /// the permanent enters.
    pub(super) fn looks_then_chooses(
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
        Some(super::abilities::sentences(&[format!(
            "{look}, then {choose}"
        )]))
    }

    /// "As this land enters, choose a basic land type. Then you may pay 2 life. If you don't, it
    /// enters tapped.": a choice as the permanent enters and, in the same paragraph after it, an
    /// "enters tapped unless you pay life" replacement.
    pub(super) fn chooses_then_may_pay_life(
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

    /// "Land that entered the battlefield under your control this turn".
    pub(super) fn lands_entered(&mut self, players: Players) -> String {
        format!(
            "land that entered the battlefield under {} control this turn",
            self.possessive(players)
        )
    }

    fn enters_with_counters(&mut self, this: &str, kind: CounterKind, n: Amount) -> String {
        let singular = format!("{} counter", kind.name());
        if let Amount::Count(objects) = n {
            let each = self.one_of_counted(*objects);
            return format!(
                "{this} enters with {} on it for each {each}",
                with_article(&singular)
            );
        }
        if let Amount::Tally(players, crate::Tally::LandsEntered, _) = n {
            let lands = self.lands_entered(players);
            return format!(
                "{this} enters with {} on it for each {lands}",
                with_article(&singular)
            );
        }
        // Beside the counters a planeswalker enters with for its loyalty.
        if let Amount::Tally(Players::You, crate::Tally::InstantsAndSorceriesCast, _) = n {
            return format!(
                "{this} enters with an additional {singular} on it for each instant and sorcery \
                 spell you've cast this turn"
            );
        }
        // The check keeps this tally to "you" and "this turn".
        if let Amount::Tally(_, crate::Tally::CreaturesDied, _) = n {
            return format!(
                "{this} enters with {} on it for each creature that died under your control this \
                 turn",
                with_article(&singular)
            );
        }
        if let Amount::ManaSpent(Objects::This) = n {
            return format!(
                "{this} enters with a number of {singular}s on it equal to the amount of mana \
                 spent to cast it"
            );
        }
        // Ulamog, the Defiler's "equal to the greatest mana value among cards in exile".
        if let Amount::Greatest(
            _,
            Objects::All {
                zone: Zone::Exile, ..
            },
        ) = n
        {
            return format!(
                "{this} enters with a number of {singular}s on it equal to {}",
                self.amount(n)
            );
        }
        if let Amount::TimesKicked = n {
            return format!(
                "{this} enters with {} on it for each time it was kicked",
                with_article(&singular)
            );
        }
        if let Amount::ManaValue(Objects::Paid(action)) = n {
            let paid = self.paid_noun(action);
            return format!(
                "{this} enters with X {singular}s on it, where X is the mana value of {paid}"
            );
        }
        if let Amount::Greatest(..) = n {
            return format!(
                "{this} enters with X {singular}s on it, where X is {}",
                self.amount(n)
            );
        }
        let counters = self.count_of(n, &singular, &format!("{singular}s"));
        format!("{this} enters with {counters} on it")
    }
}

/// How a replacement of a number of tokens or counters rewrites it.
#[derive(Clone, Copy)]
pub(super) enum Count {
    Multiply(u8),
    Plus(u8),
}

impl Count {
    /// The count `rewrite` makes: a `Plus` for every rewrite but `Multiply`, which the callers
    /// pass only with `Multiply` or `Plus`.
    pub(super) fn of(rewrite: Rewrite) -> Count {
        match rewrite {
            Rewrite::Multiply(n) => Count::Multiply(n),
            Rewrite::Plus(n) => Count::Plus(n),
            Rewrite::PlusAmount(_)
            | Rewrite::AtLeast(_)
            | Rewrite::None
            | Rewrite::ToZone(_)
            | Rewrite::ToZoneWithCounter(..)
            | Rewrite::ExileLinked
            | Rewrite::EntersTapped
            | Rewrite::EntersUntapped
            | Rewrite::PlusToken(_)
            | Rewrite::WinFlips
            | Rewrite::EntersPrepared
            | Rewrite::BecomesDay
            | Rewrite::Sunburst
            | Rewrite::EntersTappedUnlessFewLands(_)
            | Rewrite::EntersTappedUnlessYouControl(..)
            | Rewrite::EntersTappedUnlessPayLife(_)
            | Rewrite::EntersWithCounters(..)
            | Rewrite::MaySkipTurnToUntap
            | Rewrite::Instead
            | Rewrite::Also
            | Rewrite::Dredge(_)
            | Rewrite::Choose(..)
            | Rewrite::Madness
            | Rewrite::DealtTo(_)
            | Rewrite::PreventAll
            | Rewrite::PreventAndAddCounters(_)
            | Rewrite::PreventAndMill(_)
            | Rewrite::EntersUnless { .. }
            | Rewrite::ForEach { .. }
            | Rewrite::Tribute(_)
            | Rewrite::LookAtHand(_)
            | Rewrite::MayAddCounter { .. }
            | Rewrite::EntersAsForm(_)
            | Rewrite::EnterAsCopy { .. }
            | Rewrite::RevealAndShuffleIntoLibrary
            | Rewrite::MayCreateCopiesOf(_) => Count::Plus(0),
        }
    }
}
