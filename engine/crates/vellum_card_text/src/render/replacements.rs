//! The template of a replacement effect's clauses ([`Replacement`]), such as "this land
//! enters tapped".

mod as_enters;
mod others_enter;
pub(in crate::render) use others_enter::additional;
mod put_into;
mod turned_up;

use super::Ctx;
use super::conditions::adamant_color;
use super::filters::Kind;
use super::words::{number, with_article};
use crate::ability::Ability;
use crate::characteristics::{Subtype, Supertypes};
use crate::continuous::{ChosenKind, Replaced, Replacement, Rewrite};
use crate::cost::CastingKind;
use crate::effect::Players;
use crate::filter::Filter;
use crate::ids::Zone;

mod count;
mod counters;
mod happening;
pub(super) use count::Count;
use happening::{card_type_among, shuffled_instead};
pub(super) use happening::{lasting_tokens, replacement_destination};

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
        let mut clauses = match (replaces, rewrite.explicit_counter_count()) {
            (
                Replaced::Enters { objects, .. },
                Rewrite::EntersTapped | Rewrite::EnterAsCopyOf(_),
            ) => vec![self.all_enter(*objects, rewrite)],
            (_, Rewrite::EntersTapped) => vec![format!("{this} enters tapped")],
            (
                Replaced::Mill(_)
                | Replaced::GainLife(_)
                | Replaced::LoseLife(_)
                | Replaced::Proliferate(_)
                | Replaced::Surveil(_)
                | Replaced::CoinFlips { .. }
                | Replaced::RollDie(_),
                Rewrite::Plus(_)
                | Rewrite::Multiply(_)
                | Rewrite::LoseThatMuchLife
                | Rewrite::WinFlips
                | Rewrite::ExtraDieIgnoreLowest,
            )
            | (
                Replaced::Tokens { .. },
                Rewrite::PlusToken(_)
                | Rewrite::PlusTokenTo(..)
                | Rewrite::MayCreateInstead(_)
                | Rewrite::CreateInstead(_),
            )
            | (Replaced::TokensOfSubtype { .. }, Rewrite::PlusToken(_))
            | (Replaced::Tokens { .. }, Rewrite::PlusTokenEach(_))
            | (Replaced::TokensOfSubtypes(_), Rewrite::ReplaceWithTokens(_))
            | (Replaced::ModularCounters(_), Rewrite::Plus(_))
            | (Replaced::Tokens { of: Some(_), .. }, Rewrite::Multiply(_))
            | (Replaced::Enters { .. }, Rewrite::EntersUntapped)
            | (Replaced::Explore(_), Rewrite::ScryFirst(_))
            | (Replaced::SearchLibrary(_), Rewrite::SearchTop(_))
            | (Replaced::ControllerDiscardsByOpponent, Rewrite::MayRevealToLibraryTop) => {
                vec![self.replaced_happening(replaces, rewrite)]
            }
            (_, Rewrite::NoteLifeTotal) => vec![format!("as {this} enters, note your life total")],
            (Replaced::LosingGame(Players::You), Rewrite::ExileSourceAndSetLife(amount)) => {
                vec![format!(
                    "if you would lose the game, instead exile {this} and your life total becomes equal to {}",
                    self.amount(*amount)
                )]
            }
            (Replaced::LifeReducedToZeroOrLess, Rewrite::TransformAndSetLifeOrLose(n)) => vec![
                format!(
                    "if your life total would be reduced to 0 or less, instead transform {this} and your life total becomes {n}"
                ),
                format!("then if {this} didn't transform this way, you lose the game"),
            ],
            (_, Rewrite::EntersPrepared) => vec![format!("{this} enters prepared")],
            (_, Rewrite::EntersUnderChosenOpponent) => vec![format!(
                "{this} enters under the control of an opponent of your choice"
            )],
            (_, Rewrite::BecomesDay) => vec![format!(
                "if it's neither day nor night, it becomes day as {this} enters"
            )],
            (_, Rewrite::Sunburst) => vec![self.sunburst_clause(&this)],
            (_, Rewrite::Compleated) => vec![format!(
                "{this} enters with two fewer loyalty counters for each Phyrexian mana symbol life \
                 was paid for"
            )],
            (
                _,
                Rewrite::ForEach {
                    action,
                    per,
                    filter,
                },
            ) => match action {
                crate::EntryAction::Sacrifice => self.devour_clauses(&this, per, filter),
                crate::EntryAction::RevealFromHand => {
                    self.entry_choice_clauses(&this, crate::ability::EntryKeyword::Amplify, per)
                }
                crate::EntryAction::ExileFromGraveyard
                | crate::EntryAction::ExileOneFromAnyGraveyard
                | crate::EntryAction::ExileOneFromYourGraveyard => {
                    self.exiled_as_it_enters(&this, action, per, *filter)
                }
                crate::EntryAction::ReturnToHand => self.returns_as_it_enters(&this, per, *filter),
                crate::EntryAction::Process(n) => {
                    super::abilities::processes_as_it_enters(&this, n, per)
                }
            },
            (_, Rewrite::Tribute(n)) => {
                self.entry_choice_clauses(&this, crate::ability::EntryKeyword::Tribute, n)
            }
            (_, Rewrite::MayAddCounter { kind, otherwise }) => {
                super::abilities::may_add_counter_clauses(&this, kind, otherwise)
            }
            (
                _,
                Rewrite::EntersWithCounterChoice { kinds, count: 1 }
                | Rewrite::EntersWithChoiceOfCounters(kinds),
            ) => {
                let counters: Vec<String> = (kinds.iter())
                    .map(|kind| super::words::with_article(&format!("{} counter", kind.name())))
                    .collect();
                let choice = super::words::list(&counters, "or");
                vec![format!("{this} enters with your choice of {choice} on it")]
            }
            (_, Rewrite::EntersWithCounterChoice { kinds, count }) => {
                let names: Vec<_> = kinds.iter().map(|kind| kind.name().to_owned()).collect();
                let choice = super::words::list(&names, "and");
                vec![format!(
                    "{this} enters with your choice of {} different counters on it from among {choice}",
                    number(count),
                )]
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
            // The card that says it is in the graveyard, so there is no "other".
            (Replaced::Enters { objects, .. }, Rewrite::EntersWithCounters(kind, n))
                if ability.zones() == crate::ids::ZoneSet::GRAVEYARD =>
            {
                let each = self.each_enters_with_counters(*objects, kind, *n);
                vec![format!("as long as {this} is in your graveyard, {each}")]
            }
            (Replaced::Enters { objects, .. }, Rewrite::EntersWithCounters(kind, n)) => {
                vec![self.others_enter_with_counters(*objects, kind, *n)]
            }
            (Replaced::Enters { objects, .. }, Rewrite::EntersWithCountersAs(kind, n, subtype)) => {
                vec![self.others_enter_as(*objects, kind, *n, subtype)]
            }
            // The definition check refuses it of anything but other permanents entering.
            (_, Rewrite::EntersWithCountersAs(..)) => Vec::new(),
            (Replaced::ThisTurnedFaceUp, Rewrite::EntersWithCounters(kind, n)) => {
                vec![self.turned_up_with_counters(&this, kind, *n)]
            }
            (_, Rewrite::EntersWithCounters(kind, n)) => {
                vec![self.enters_with_counters(&this, kind, *n)]
            }
            (
                _,
                Rewrite::EntersTappedUnlessRevealOrControl(_)
                | Rewrite::EntersTappedUnlessReveal(_),
            ) => self.reveal_clauses(&this, rewrite),
            (
                _,
                Rewrite::RevealOrControlCounter {
                    filter,
                    kind,
                    count,
                },
            ) => {
                let card = Kind::Card(None);
                let counters = self.enters_with_counters(&this, kind, crate::Amount::Fixed(count));
                vec![
                    format!(
                        "as {this} enters, you may reveal {} from your hand",
                        self.noun(*filter, card).indefinite(card)
                    ),
                    format!(
                        "if you do or if you control {}, {counters}",
                        self.controlled(1, *filter)
                    ),
                ]
            }
            (Replaced::Learn, Rewrite::ReturnToBattlefield) => vec![format!(
                "as long as {this} is in your graveyard, if you would learn, you may instead \
                 return {this} to the battlefield"
            )],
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
            (_, Rewrite::ChooseRandomNumber { min, max }) => {
                let choices = if max - min <= 5 {
                    let nums: Vec<String> = (min..=max).map(|n| n.to_string()).collect();
                    super::words::list(&nums, "or")
                } else {
                    format!("a number between {min} and {max}")
                };
                vec![format!("as {this} enters, choose {choices} at random")]
            }
            (Replaced::ThisEnters, Rewrite::Also) => {
                let mut clauses = self.body(ability.body());
                super::clauses::prefix(&mut clauses, &format!("as {this} enters, "));
                clauses
            }
            (_, Rewrite::ChoosePermanent { among, optional }) => {
                let kind = Kind::Permanent;
                let what = self.noun(*among, kind).singular(kind);
                if optional {
                    vec![format!("as {this} enters, you may choose a {what}")]
                } else {
                    let article = if self.is_one_of(among) {
                        "another"
                    } else {
                        "a"
                    };
                    vec![format!("as {this} enters, choose {article} {what}")]
                }
            }
            (_, Rewrite::PutCounterOnControlled { among, kind }) => {
                let what = self.controlled(1, *among);
                let counter = with_article(kind.name());
                vec![format!(
                    "as {this} enters, put {counter} counter on {what} you control"
                )]
            }
            (_, Rewrite::LookAtHand(players)) => {
                vec![format!("as {this} enters, {}", self.look_at_hand(players))]
            }
            (_, Rewrite::NameFromHands(players, among)) => {
                self.name_from_hands(&this, players, *among)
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
                    type_counters,
                },
            ) => {
                let mut copy = self.enter_as_copy(*of, zone, tapped, except, duration);
                if ability.is_only_if_embalmed() {
                    let condition = format!(", except if {this} was embalmed, ");
                    copy = (copy.replacen(", except ", &condition, 1)).replacen(
                        "it has no mana cost",
                        "the token has no mana cost",
                        1,
                    );
                }
                let mut clauses = vec![super::copies::with_type_counters(copy, type_counters)];
                if let Some(linked) = when_you_do {
                    clauses.extend(self.reflexive_after(None, linked, true));
                }
                clauses
            }
            (
                _,
                Rewrite::EnterAsCopyWithCounter { .. } | Rewrite::EnterAsCopyWithCounters { .. },
            ) => {
                vec![self.copy_entering_with_counters(rewrite)]
            }
            (_, Rewrite::EntersAsForm(forms)) => vec![self.enters_as_form(forms)],
            (Replaced::PutInto(&objects, zone), Rewrite::ToZone(instead)) => {
                vec![self.replaced_put_into(objects, zone, instead, None)]
            }
            (Replaced::PutIntoNotCycled(&objects, zone), Rewrite::ToZone(instead)) => {
                vec![self.replaced_put_into_not_cycled(objects, zone, instead)]
            }
            (Replaced::PutInto(&objects, zone), Rewrite::ToZoneWithCounters(instead, kind, n)) => {
                vec![self.replaced_put_into(objects, zone, instead, Some((kind, n)))]
            }
            (Replaced::ThisDies, Rewrite::ToZoneWithCounters(Zone::Exile, kind, n)) => {
                let counters = super::arrival::render_counters(kind, n);
                vec![format!(
                    "if {this} would die, instead exile it with {counters} on it"
                )]
            }
            (Replaced::Dies(&objects), Rewrite::ExileLinked) => {
                vec![self.exiled_dying(objects, ability)]
            }
            (Replaced::Dies(&objects), Rewrite::ToZone(instead)) => {
                let what = (self.noun(objects, Kind::Permanent)).indefinite(Kind::Permanent);
                vec![format!(
                    "if {what} would die, {}",
                    replacement_destination(instead)
                )]
            }
            (Replaced::Destroyed(objects), Rewrite::Instead) => {
                vec![self.instead_of_destroying(objects, ability)]
            }
            (Replaced::ThisDies, Rewrite::ToZone(instead)) => {
                vec![format!(
                    "if {this} would die, {}",
                    replacement_destination(instead)
                )]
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
            (Replaced::ThisUntapsInUntapStep, Rewrite::RemoveCounterToUntap(kind)) => {
                let counter = super::words::with_article(&format!("{} counter", kind.name()));
                vec![format!(
                    "if {this} would untap during your untap step, remove {counter} from it \
                     instead. If you do, untap it"
                )]
            }
            (Replaced::BeginTurn, Rewrite::MaySkipTurnToUntap) => vec![format!(
                "if you would begin your turn while {this} is tapped, you may skip that turn instead. If you do, untap {this}"
            )],
            (Replaced::BeginExtraTurn(players), Rewrite::SkipExtraTurn) => {
                vec![self.skipped_extra_turn(players)]
            }
            (Replaced::ThisDies, Rewrite::ExileAndTakeTurn) => vec![format!(
                "if {this} would be put into a graveyard from the battlefield, instead exile it \
                 and take an extra turn after this one"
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
            (Replaced::Damage(matching), Rewrite::Prevent(n)) => {
                vec![self.replaced_damage(*matching, super::prevention::Dealt::Prevented(n))]
            }
            (Replaced::Damage(matching), Rewrite::PreventCounted(amount)) => {
                vec![self.replaced_damage(*matching, super::prevention::Dealt::PreventedX(*amount))]
            }
            (Replaced::Damage(matching), Rewrite::PreventAllBut(n)) => {
                vec![self.replaced_damage(*matching, super::prevention::Dealt::AllButPrevented(n))]
            }
            (Replaced::Damage(matching), Rewrite::PreventHalfRoundedUp) => {
                vec![self.half_prevented(*matching)]
            }
            (Replaced::Damage(matching), Rewrite::PreventAndExileTop) => {
                vec![self.prevented_to_exile(*matching)]
            }
            (Replaced::Damage(matching), Rewrite::PreventAndMill(players)) => {
                vec![self.prevented_to_mill(*matching, players, 1)]
            }
            (Replaced::Damage(matching), Rewrite::PreventAndMillTimes { players, times }) => {
                vec![self.prevented_to_mill(*matching, players, times)]
            }
            (Replaced::Damage(matching), Rewrite::InsteadDamagedPlayerMills) => {
                vec![self.damaged_player_mills(*matching)]
            }
            (Replaced::Damage(matching), Rewrite::PreventAndBothDrawHalf) => {
                vec![self.prevented_and_both_draw(*matching)]
            }
            (Replaced::Damage(matching), Rewrite::PreventAndPutCounter(kind)) => {
                vec![self.prevented_matching_for_a_counter(*matching, kind)]
            }
            (Replaced::Damage(matching), Rewrite::AsCounters(kind)) => {
                vec![self.damage_as_counters(*matching, kind)]
            }
            (Replaced::DamageTo(players), Rewrite::PreventAll) => {
                vec![self.prevented_to(players)]
            }
            (Replaced::DamageTo(players), Rewrite::PreventAndPutCounter(kind)) => {
                let whom = self.player(players);
                vec![super::prevention::prevented_for_a_counter(
                    &whom, &this, kind,
                )]
            }
            (Replaced::DamageToThis, Rewrite::PreventAndPutCounter(kind)) => {
                vec![super::prevention::prevented_for_a_counter(
                    &this, &this, kind,
                )]
            }
            (Replaced::NoncombatDamageToThis, Rewrite::PreventAndAddCounters(kind)) => {
                let counter = super::words::with_article(&format!("{} counter", kind.name()));
                vec![
                    format!("if noncombat damage would be dealt to {this}, prevent that damage"),
                    format!("put {counter} on {this} for each 1 damage prevented this way"),
                ]
            }
            (Replaced::DamageToThis, Rewrite::PreventAndAddCounters(kind)) => {
                let name = kind.name();
                vec![format!(
                    "if damage would be dealt to {this}, prevent that damage and put that many \
                     {name} counters on it"
                )]
            }
            // The condition stands before it: "if you control a creature, damage that would ...".
            (Replaced::DamageTo(players), Rewrite::DamageLifeFloor(n)) => {
                vec![self.life_floor(players, n)]
            }
            (Replaced::AllLoyaltyFromDamage(filter), Rewrite::LeaveOneLoyalty) => {
                let kind = Kind::Permanent;
                let whom = self.noun(*filter, kind).indefinite(kind);
                vec![format!(
                    "if damage dealt to {whom} would result in all loyalty counters on it being \
                     removed, instead all but one of those counters are removed"
                )]
            }
            (Replaced::DamageToThis, Rewrite::PreventAndRemoveOneCounter(kind)) => {
                let name = kind.name();
                vec![format!(
                    "if damage would be dealt to {this} while it has a {name} counter on it, \
                     prevent that damage and remove a {name} counter from it"
                )]
            }
            (Replaced::DamageToThis, Rewrite::PreventAlwaysAndRemoveOneCounter(kind)) => {
                let counter = with_article(&format!("{} counter", kind.name()));
                vec![format!(
                    "if {this} would be dealt damage, prevent that damage and remove {counter} \
                     from it"
                )]
            }
            (Replaced::DamageToThis, Rewrite::PreventAndRemoveCounters(kind, then)) => {
                let name = kind.name();
                let mut clauses = vec![format!(
                    "if damage would be dealt to {this} while it has a {name} counter on it, \
                     prevent that damage and remove that many {name} counters from it"
                )];
                if let Some(then) = then {
                    clauses.extend(self.reflexive_led(
                        &format!("one or more counters are removed from {this} this way"),
                        then,
                        false,
                    ));
                }
                clauses
            }
            (Replaced::DamageToThis, Rewrite::PreventAndRemoveUpTo(kind)) => {
                let name = kind.name();
                vec![format!(
                    "if damage would be dealt to {this}, prevent that damage and remove that many \
                     {name} counters from it"
                )]
            }
            (Replaced::DamageToThis, Rewrite::PreventAndTrigger(then)) => {
                let mut clauses = vec![format!(
                    "if damage would be dealt to {this}, prevent that damage"
                )];
                clauses.extend(self.when_prevented(then));
                clauses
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
            // "Instead you get one poison counter and you can't get additional poison counters this
            // turn": the rule change is the ability's body.
            (Replaced::Counters { kind, .. }, Rewrite::OneThenChangeRule) => {
                let kind = kind.map_or("", |kind| kind.name());
                let change = self.body(ability.body()).join(" and ");
                vec![format!(
                    "if you would get one or more {kind} counters, instead you get one {kind} counter \
                     and {change} this turn"
                )]
            }
            (
                Replaced::Tokens { .. } | Replaced::Counters { .. },
                Rewrite::Multiply(_)
                | Rewrite::Plus(_)
                | Rewrite::Minus(_)
                | Rewrite::HalveRoundedDown,
            ) => vec![self.replaced_number(replaces, Count::of(rewrite))],
            (
                Replaced::None
                | Replaced::ThisEnters
                | Replaced::ThisTurnedFaceUp
                | Replaced::Draw(..)
                | Replaced::DrawOfAny(_)
                | Replaced::PutInto(..)
                | Replaced::PutIntoNotCycled(..)
                | Replaced::Dies(_)
                | Replaced::Enters { .. }
                | Replaced::Discarded
                | Replaced::DiscardedByOpponent
                | Replaced::ControllerDiscardsByOpponent
                | Replaced::ThisPutInto(_)
                | Replaced::ThisDies
                | Replaced::Learn
                | Replaced::Destroyed(_)
                | Replaced::NextEnter(_)
                | Replaced::BeginTurn
                | Replaced::BeginExtraTurn(_)
                | Replaced::ThisUntapsInUntapStep
                | Replaced::Damage(_)
                | Replaced::DamageTo(_)
                | Replaced::DamageToThis
                | Replaced::NoncombatDamageToThis
                | Replaced::AllLoyaltyFromDamage(_)
                | Replaced::Tokens { .. }
                | Replaced::TokensOfSubtype { .. }
                | Replaced::TokensOfSubtypes(_)
                | Replaced::ModularCounters(_)
                | Replaced::Mill(_)
                | Replaced::GainLife(_)
                | Replaced::LosingGame(_)
                | Replaced::LifeReducedToZeroOrLess
                | Replaced::LoseLife(_)
                | Replaced::CoinFlips { .. }
                | Replaced::Explore(_)
                | Replaced::Proliferate(_)
                | Replaced::Surveil(_)
                | Replaced::SearchLibrary(_)
                | Replaced::RollDie(_)
                | Replaced::Counters { .. },
                Rewrite::None
                | Rewrite::ToZone(_)
                | Rewrite::ToZoneWithCounter(..)
                | Rewrite::ToZoneWithCounters(..)
                | Rewrite::ExileLinked
                | Rewrite::MaySkipTurnToUntap
                | Rewrite::SkipExtraTurn
                | Rewrite::ExileAndTakeTurn
                | Rewrite::RemoveCounterToUntap(_)
                | Rewrite::Instead
                | Rewrite::Also
                | Rewrite::ExileSourceAndSetLife(_)
                | Rewrite::TransformAndSetLifeOrLose(_)
                | Rewrite::LoseThatMuchLife
                | Rewrite::OneThenChangeRule
                | Rewrite::Dredge(_)
                | Rewrite::Multiply(_)
                | Rewrite::PlusAmount(_)
                | Rewrite::AtLeast(_)
                | Rewrite::PreventCounted(_)
                | Rewrite::Plus(_)
                | Rewrite::PlusToken(_)
                | Rewrite::PlusTokenTo(..)
                | Rewrite::PlusTokenEach(_)
                | Rewrite::ReplaceWithTokens(_)
                | Rewrite::EntersUntapped
                | Rewrite::WinFlips
                | Rewrite::ExtraDieIgnoreLowest
                | Rewrite::AttachToChosenPlayer
                | Rewrite::BecomeCopyOf { .. }
                | Rewrite::ScryFirst(_)
                | Rewrite::Madness
                | Rewrite::DealtTo(_)
                | Rewrite::PreventAll
                | Rewrite::PreventAndAddCounters(_)
                | Rewrite::PreventAndPutCounter(_)
                | Rewrite::PreventAndRemoveOneCounter(_)
                | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
                | Rewrite::InsteadDamagedPlayerMills
                | Rewrite::PreventAndRemoveCounters(..)
                | Rewrite::PreventAndRemoveUpTo(_)
                | Rewrite::PreventAndTrigger(_)
                | Rewrite::PreventAndMill(_)
                | Rewrite::MayCreateInstead(_)
                | Rewrite::CreateInstead(_)
                | Rewrite::PreventAndMillTimes { .. }
                | Rewrite::PreventAndBothDrawHalf
                | Rewrite::PreventHalfRoundedUp
                | Rewrite::PreventAndExileTop
                | Rewrite::LeaveOneLoyalty
                | Rewrite::Prevent(_)
                | Rewrite::PreventAllBut(_)
                | Rewrite::CreateUnder(_)
                | Rewrite::HalveRoundedDown
                | Rewrite::EnterAsCopyOf(_)
                | Rewrite::DamageLifeFloor(_)
                | Rewrite::Minus(_)
                | Rewrite::AsCounters(_)
                | Rewrite::SearchTop(_)
                | Rewrite::MayRevealToLibraryTop
                | Rewrite::RevealAndShuffleIntoLibrary
                | Rewrite::MayCreateCopiesOf(_)
                | Rewrite::ReturnToBattlefield,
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
            // "This creature enters tapped unless it's your turn."
            if rewrite == Rewrite::EntersTapped
                && condition
                    == crate::Condition::Not(&crate::Condition::TurnOf(crate::Players::You))
            {
                if let Some(first) = clauses.first_mut() {
                    first.push_str(" unless it's your turn");
                }
                return clauses;
            }
            // "As long as a permanent left the battlefield under your control this turn, if a source
            // you control would deal noncombat damage": revolt's condition stands before the "if".
            // "As long as you control a creature, if damage dealt to a planeswalker" does too.
            if matches!(replaces, Replaced::AllLoyaltyFromDamage(_))
                || matches!(replaces, Replaced::Damage(_))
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
            (
                Rewrite::EntersWithCounters(..)
                | Rewrite::EntersWithChoiceOfCounters(_)
                | Rewrite::EntersWithCounterChoice { .. },
                crate::Condition::Paid(CastingKind::Escape),
            ) => Some(first.replacen(" enters with ", " escapes with ", 1)),
            (Rewrite::EntersWithCounters(..), crate::Condition::Paid(_)) => {
                let test = self.condition(condition);
                let first = first.replacen(&self.this, "it", 1);
                Some(format!("if {test}, {first}"))
            }
            (Rewrite::EntersWithCounters(..), crate::Condition::SpentMana(cost))
                if adamant_color(cost).is_some() =>
            {
                Some(format!("if {}, {first}", self.condition(condition)))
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
            | Replaced::TokensOfSubtype { .. }
            | Replaced::TokensOfSubtypes(_)
            | Replaced::ModularCounters(_)
            | Replaced::ThisEnters
            | Replaced::ThisTransforms
            | Replaced::ThisTurnedFaceUp
            | Replaced::Draw(..)
            | Replaced::DrawOfAny(_)
            | Replaced::PutInto(..)
            | Replaced::PutIntoNotCycled(..)
            | Replaced::Dies(_)
            | Replaced::Enters { .. }
            | Replaced::Discarded
            | Replaced::DiscardedByOpponent
            | Replaced::ControllerDiscardsByOpponent
            | Replaced::ThisPutInto(_)
            | Replaced::ThisDies
            | Replaced::Learn
            | Replaced::Destroyed(_)
            | Replaced::NextEnter(_)
            | Replaced::BeginTurn
            | Replaced::BeginExtraTurn(_)
            | Replaced::ThisUntapsInUntapStep
            | Replaced::Damage(_)
            | Replaced::DamageTo(_)
            | Replaced::Mill(_)
            | Replaced::GainLife(_)
            | Replaced::LosingGame(_)
            | Replaced::LifeReducedToZeroOrLess
            | Replaced::LoseLife(_)
            | Replaced::CoinFlips { .. }
            | Replaced::Explore(_)
            | Replaced::AllLoyaltyFromDamage(_)
            | Replaced::Proliferate(_)
            | Replaced::Surveil(_)
            | Replaced::SearchLibrary(_)
            | Replaced::RollDie(_)
            | Replaced::DamageToThis
            | Replaced::NoncombatDamageToThis => String::new(),
        }
    }
}
