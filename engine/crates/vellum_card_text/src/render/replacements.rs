//! The template of a replacement effect's clauses ([`Replacement`]), such as "this land
//! enters tapped".

mod as_enters;
mod conditioned;
mod damage;
mod entering_attached;
pub(in crate::render) use as_enters::choose_together;
mod life_paid;
mod others_enter;
pub(in crate::render) use others_enter::additional;
mod prevented;
mod put_into;
mod turned_up;
mod worded_after;

use super::Ctx;
use super::filters::Kind;
use super::words::{number, with_article};
use crate::ability::Ability;
use crate::continuous::{Duration, Replaced, Replacement, Rewrite};
use crate::effect::{Amount, Players};
use crate::ids::Zone;

mod chosen_as_enters;
mod copying;
mod count;
mod counters;
mod dying;
mod happening;
mod unless;
pub(super) use count::Count;
use dying::this_dies;
pub(super) use happening::{lasting_tokens, replacement_destination};
use happening::{shuffled_instead, would_die};

impl Ctx {
    /// A replacement effect's clauses, such as "this land enters tapped" or "if you would
    /// draw a card while your library has no cards in it, you win the game instead"
    /// ([CR 614.1](https://yawgatog.com/resources/magic-rules/#R6141)).
    pub(super) fn replacement(&mut self, ability: &Ability) -> Vec<String> {
        let this = self.this.clone();
        let &Replacement { replaces, rewrite } =
            ability.replacement().unwrap_or(&Replacement::NONE);
        let mut clauses = match (replaces, rewrite.explicit_counter_count()) {
            (
                Replaced::Enters { objects, .. },
                Rewrite::EntersTapped | Rewrite::EnterAsCopyOf(_),
            ) => vec![self.all_enter(*objects, rewrite)],
            (Replaced::EntersPlayed(objects), Rewrite::EntersTapped) => {
                // The filter's controller is the player who played it.
                let entering = self.all_enter(*objects, rewrite);
                vec![
                    entering
                        .replace("your opponents control", "played by your opponents")
                        .replace("you control", "played by you"),
                ]
            }
            (Replaced::Enters { objects, .. }, Rewrite::EntersTappedAndAttacking) => {
                vec![self.enters_attacking(*objects)]
            }
            (_, Rewrite::EntersTapped) => vec![format!("{this} enters tapped")],
            (
                Replaced::Mill(_)
                | Replaced::GainLifeByOwnSpellOrAbility
                | Replaced::GainLife(_)
                | Replaced::LoseLife(_)
                | Replaced::RadiationLoss
                | Replaced::Proliferate(_)
                | Replaced::Surveil(_)
                | Replaced::Scry(_)
                | Replaced::CoinFlips { .. }
                | Replaced::VillainousChoice(_)
                | Replaced::CopySpell(_)
                | Replaced::RollDie(_),
                Rewrite::Plus(_)
                | Rewrite::Multiply(_)
                | Rewrite::DrawInstead
                | Rewrite::LoseThatMuchLife
                | Rewrite::GainNoLife
                | Rewrite::GainThatMuchLife
                | Rewrite::WinFlips
                | Rewrite::FlipTwoIgnoreOne
                | Rewrite::AdditionalVillainousChoice
                | Rewrite::ExtraSpellCopy
                | Rewrite::ExtraDieIgnoreLowest
                | Rewrite::ExtraDieChooseIgnored
                | Rewrite::AdjustDie { .. }
                | Rewrite::PaidRerollOnce(_)
                | Rewrite::ExchangeDieWithBasePt { .. }
                | Rewrite::ExtraPlanarDie,
            )
            | (
                Replaced::Tokens { .. },
                Rewrite::PlusToken(_)
                | Rewrite::PlusTokenTo(..)
                | Rewrite::MayCreateInstead(_)
                | Rewrite::FirstTokensAsChosenCopies(_)
                | Rewrite::CreateInstead(_),
            )
            | (Replaced::TokensOfSubtype { .. }, Rewrite::PlusToken(_))
            | (Replaced::Tokens { .. }, Rewrite::PlusTokenEach(_))
            | (Replaced::TokensOfSubtypes(_), Rewrite::ReplaceWithTokens(_))
            | (Replaced::ModularCounters(_), Rewrite::Plus(_))
            | (Replaced::Tokens { of: Some(_), .. }, Rewrite::Multiply(_))
            | (Replaced::Enters { .. }, Rewrite::EntersUntapped)
            | (Replaced::Explore(_), Rewrite::ScryFirst(_) | Rewrite::ExploreTwice)
            | (Replaced::ControllerDiscardsByEffect, Rewrite::EffectDiscardToTop)
            | (Replaced::Connive(_), Rewrite::DrawFirst(_))
            | (Replaced::AllLoyaltyFromDamage(_), Rewrite::LeaveOneLoyalty)
            | (
                Replaced::DamageToThis,
                Rewrite::InsteadSacrificePermanents | Rewrite::DealAndClearPriorDamage,
            )
            | (Replaced::SearchLibrary(_), Rewrite::SearchTop(_))
            | (Replaced::CounteredByYou, Rewrite::ExileAndMayPlayFree)
            | (Replaced::DiscardedByOpponent, Rewrite::ToZoneWithCounters(..))
            | (Replaced::ControllerDiscardsByOpponent, Rewrite::MayRevealToLibraryTop) => {
                vec![self.replaced_happening(replaces, rewrite)]
            }
            (_, Rewrite::NoteLifeTotal) => vec![format!("as {this} enters, note your life total")],
            (_, Rewrite::PayLifeAsEnters) => {
                vec![format!("as {this} enters, pay any amount of life")]
            }
            (_, Rewrite::PayLifeAsEntersUpTo(&most)) => self.pay_life_up_to(most),
            (_, Rewrite::LoseLifeAsEnters(amount)) => {
                let lost = if *amount == Amount::Life(Players::You) {
                    "life equal to your life total".to_owned()
                } else {
                    format!("{} life", self.amount(*amount))
                };
                vec![format!("as {this} enters, you lose {lost}")]
            }
            (Replaced::Planeswalk, Rewrite::OrderPlanarTopTwo) => vec![
                "if you would planeswalk, instead look at the top two cards of your planar deck, \
                 put one on the bottom of your planar deck and the other on top, then planeswalk"
                    .to_owned(),
            ],
            (
                Replaced::LosingGame(Players::You),
                Rewrite::ExileSourceAndSetLife(Amount::Fixed(n)),
            ) => vec![format!(
                "if you would lose the game, instead exile {this} and your life total becomes {n}"
            )],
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
            ) => self.for_each_as_it_enters(&this, action, per, filter),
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
            (_, Rewrite::EntersWithChosenCounters { kinds, .. }) => {
                let names: Vec<_> = kinds.iter().map(|kind| kind.name().to_owned()).collect();
                let choice = super::words::list(&names, "or");
                vec![format!(
                    "for each creature card exiled this way, {this} enters with a {choice} counter on it"
                )]
            }
            (Replaced::EntersFor { objects, players }, Rewrite::ThenSacrifice(sacrificed)) => {
                vec![self.puts_then_sacrifices(objects, players, *sacrificed)]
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
            (Replaced::EntersNotCastFromHand(objects), Rewrite::EntersWithCounters(kind, n)) => {
                vec![self.not_cast_enter_with_counters(*objects, kind, *n)]
            }
            (Replaced::Enters { objects, .. }, Rewrite::EntersWithCountersAs(kind, n, subtype)) => {
                vec![self.others_enter_as(*objects, kind, *n, subtype)]
            }
            (Replaced::ThisTurnedFaceUp, Rewrite::EntersWithCounters(kind, n)) => {
                vec![self.turned_up_with_counters(&this, kind, *n)]
            }
            (Replaced::ThisEnters, Rewrite::EntersWithCountersAnd(kind, n, keywords)) => {
                let counters = self.enters_with_counters(&this, kind, *n);
                let kw = super::words::list(&super::words::keywords(keywords), "and");
                // "With flying and with X +1/+1 counters on it, where X is ...": what X is ends the
                // sentence.
                let (enters, with) = (format!("{this} enters with "), ", where X is ");
                vec![match counters.strip_prefix(&enters) {
                    Some(counted) if counted.contains(with) => {
                        format!("{enters}{kw} and with {counted}")
                    }
                    _ => format!("{counters} and with {kw}"),
                }]
            }
            (Replaced::ThisEnters, Rewrite::EntersWithCountersAndAbility(kind, n, grant)) => {
                let counters = self.enters_with_counters(&this, kind, *n);
                vec![format!("{counters} and with {}", self.granted(grant))]
            }
            (Replaced::Enters { objects, .. }, Rewrite::WithEachCounterKindOn(source)) => {
                vec![self.others_enter_with_each_kind_on(*objects, source)]
            }
            (Replaced::Enters { objects, .. }, Rewrite::EnterModified(changes)) => {
                vec![self.others_enter_modified(*objects, changes)]
            }
            // The definition check refuses these outside their expected replacement event.
            (
                _,
                Rewrite::EntersWithCountersAs(..)
                | Rewrite::EntersWithCountersAnd(..)
                | Rewrite::EntersWithCountersAndAbility(..)
                | Rewrite::WithEachCounterKindOn(_)
                | Rewrite::EnterModified(_),
            ) => Vec::new(),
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
            (_, Rewrite::EnterTappedForCounters(kind, n)) => vec![
                format!("you may have {this} enter tapped"),
                format!(
                    "if you do, {}",
                    self.player_gets_counters(crate::Players::You, kind, crate::Amount::Fixed(n))
                ),
            ],
            (Replaced::ThisAttaches(&to), Rewrite::Choose(kind, among)) => {
                self.as_attached(&this, to, kind, among)
            }
            (Replaced::ThisAttaches(_), rewrite) | (_, rewrite @ Rewrite::ChooseCard(_)) => {
                vec![self.chooses_as_attached(&this, replaces, rewrite)]
            }
            (_, Rewrite::ChooseKeywords { .. } | Rewrite::ChooseSharedCardType(_)) => {
                self.chosen_as_enters(&this, rewrite)
            }
            (Replaced::ThisTransforms, rewrite) => self.as_transforms(&this, rewrite, ability),
            (
                _,
                Rewrite::Choose(..)
                | Rewrite::ChooseNamesWithOpponent { .. }
                | Rewrite::ChooseOpponentSecretly
                | Rewrite::ChooseByOpponent(_)
                | Rewrite::ChooseRandomNumber { .. }
                | Rewrite::ChoosePermanent { .. },
            ) => self.chosen_as_enters(&this, rewrite),
            (_, Rewrite::EnterWithRolledCounters(roll)) => self.enters_with_rolled(&this, roll),
            (_, Rewrite::EnterWithRolledBasePt { sides }) => {
                as_enters::enters_with_rolled_size(&this, sides)
            }
            (Replaced::ThisEnters, Rewrite::Also) => {
                let mut clauses = self.body(ability.body());
                super::clauses::prefix(&mut clauses, &format!("as {this} enters, "));
                clauses
            }
            (_, Rewrite::ExchangeRulesTextWithChosen(among)) => {
                let kind = Kind::Permanent;
                let what = self.noun(*among, kind).singular(kind);
                vec![format!(
                    "as {this} enters, you may exchange its text box and another {what}'s"
                )]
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
            (_, Rewrite::EntersUnless { cost, may }) => self.enters_unless(&this, cost, may),
            (_, Rewrite::SacrificeAllFirst(of)) => self.sacrifice_all_first(&this, *of),
            (Replaced::ThisTurnedFaceUp, Rewrite::EnterAsCopy { of, except, .. }) => {
                self.turned_up_as_copy("is turned face up", *of, except)
            }
            (_, Rewrite::EnterAsCopy { .. }) => self.enters_as_copy(&this, rewrite, ability),
            (
                _,
                Rewrite::EnterAsCopyWithCounter { .. } | Rewrite::EnterAsCopyWithCounters { .. },
            ) => {
                vec![self.copy_entering_with_counters(rewrite)]
            }
            (_, Rewrite::EnterAsCopyGaining { of, except, unless }) => {
                vec![self.copy_gaining(*of, except, unless)]
            }
            (_, Rewrite::EnterAsCopyThenGain { of, zone, keywords }) => {
                let copy = self.enter_as_copy(*of, zone, false, None, Duration::Indefinite);
                Self::copy_then_gains(&copy, keywords)
            }
            (_, Rewrite::EnterAsCopyWithCopiedCounters { of, except }) => vec![
                self.enter_as_copy(*of, Zone::Battlefield, false, except, Duration::Indefinite),
                "if you do, it enters with additional counters on it equal to the same number and \
                 kinds of counters the copied permanent has on it"
                    .to_owned(),
            ],
            (_, Rewrite::CopyOneExilePair { filter }) => self.copies_one_exiled(&this, *filter),
            (Replaced::ThisTurnedFaceUp, Rewrite::EntersAsForm(forms)) => {
                vec![self.turned_up_as_form(&this, forms)]
            }
            (_, Rewrite::EntersAsForm(forms)) => vec![self.enters_as_form(forms)],
            (_, Rewrite::EntersAsFlippedForm(&forms)) => self.enters_as_flipped_form(&this, forms),
            (_, Rewrite::MayAttachTo(among)) => vec![self.turned_up_attached(&this, *among)],
            (_, Rewrite::EntersAttachedToChosen(among)) => self.enters_attached(&this, *among),
            (Replaced::PutInto(&objects, zone), Rewrite::ToZone(instead)) => {
                vec![self.replaced_put_into(objects, zone, instead, None)]
            }
            (Replaced::PutInto(&objects, zone), Rewrite::RevealAndPutOnBottom) => {
                vec![self.put_on_bottom_instead(objects, zone)]
            }
            (Replaced::PutIntoNotCycled(&objects, zone), Rewrite::ToZone(instead)) => {
                vec![self.replaced_put_into_not_cycled(objects, zone, instead)]
            }
            (Replaced::PutInto(&objects, zone), Rewrite::ToZoneWithCounters(instead, kind, n)) => {
                vec![self.replaced_put_into(objects, zone, instead, Some((kind, n)))]
            }
            (Replaced::Dies(&objects), Rewrite::ExileLinked) => {
                vec![self.exiled_dying(objects, ability)]
            }
            (Replaced::Dies(&objects), Rewrite::ExileThenTrigger(then)) => {
                let what = (self.noun(objects, Kind::Permanent)).indefinite(Kind::Permanent);
                let mut clauses = vec![would_die(&what, Zone::Exile)];
                clauses.extend(self.reflexive_after(None, then, true));
                clauses
            }
            (Replaced::Dies(&objects), Rewrite::ToZone(instead)) => {
                let what = (self.noun(objects, Kind::Permanent)).indefinite(Kind::Permanent);
                vec![would_die(&what, instead)]
            }
            (Replaced::OtherDies(&objects), Rewrite::ToZone(instead)) => {
                let noun = self.noun(objects, Kind::Permanent);
                let what = format!("another {}", noun.singular(Kind::Permanent));
                vec![would_die(&what, instead)]
            }
            (Replaced::LosingGame(_), Rewrite::Instead) => self.instead_of_losing(ability),
            (Replaced::Destroyed(objects), Rewrite::Instead | Rewrite::Regenerate) => {
                vec![self.instead_of_destroying(objects, ability)]
            }
            (Replaced::DestroyedMatching(&objects), Rewrite::Instead) => {
                vec![self.instead_of_destroying_another(objects, ability)]
            }
            (Replaced::ThisDies, rewrite) if let Some(clause) = this_dies(&this, rewrite) => {
                vec![clause]
            }
            (Replaced::ThisLeaves, Rewrite::ToZone(Zone::Exile)) => vec![format!(
                "if {this} would leave the battlefield, exile it instead of putting it anywhere \
                 else"
            )],
            (Replaced::BeginStep(step), Rewrite::MaySkipStepForLife(life)) => vec![format!(
                "if you would begin your {}, you may skip that step instead. If you do, you gain \
                 {life} life",
                super::words::step_name(step)
            )],
            (Replaced::ThisPutInto(Zone::Graveyard), Rewrite::ToZone(Zone::Exile)) => {
                vec![format!(
                    "if {this} would be put into a graveyard from anywhere, exile it instead"
                )]
            }
            (Replaced::ThisPutInto(zone), Rewrite::RevealAndShuffleIntoLibrary) => {
                vec![shuffled_instead(&this, zone)]
            }
            (Replaced::ThisEntersUnpaid, Rewrite::ToZone(Zone::Exile)) => vec![format!(
                "if {this} would enter and it wasn't cast or no mana was spent to cast it, \
                 exile it instead"
            )],
            (Replaced::DiscardedByOpponent, Rewrite::ToZone(Zone::Battlefield)) => vec![format!(
                "if a spell or ability an opponent controls causes you to discard {this}, put \
                 it onto the battlefield instead of putting it into your graveyard"
            )],
            (Replaced::Enters { objects, not_cast }, Rewrite::ToZone(instead)) => {
                vec![self.replaced_enter(*objects, not_cast, instead)]
            }
            (Replaced::Draw(players, draws), Rewrite::Instead | Rewrite::MayInstead) => {
                return self.replaced_draw(ability, players, draws);
            }
            (Replaced::Draw(players, _), Rewrite::DrawFromBottom) => {
                return vec![self.drawn_from_bottom(ability, players)];
            }
            (Replaced::DrawOfAny(players), Rewrite::Plus(n)) => {
                return vec![self.replaced_draw_count(ability, players, n)];
            }
            (Replaced::DrawOfAny(players), Rewrite::SplitOpponentDraw) => {
                vec![self.split_draw(players)]
            }
            (Replaced::ThisUntapsInUntapStep, Rewrite::RemoveCounterToUntap(kind)) => {
                let counter = super::words::with_article(&format!("{} counter", kind.name()));
                vec![format!(
                    "if {this} would untap during your untap step, remove {counter} from it \
                     instead. If you do, untap it"
                )]
            }
            (
                Replaced::UntapsInUntapStep(&permanents),
                Rewrite::RemoveAllCountersInsteadOfUntapping(kind),
            ) => vec![self.loses_counters_instead_of_untapping(permanents, kind)],
            (Replaced::BeginTurn, Rewrite::MaySkipTurnToUntap) => vec![format!(
                "if you would begin your turn while {this} is tapped, you may skip that turn instead. If you do, untap {this}"
            )],
            (Replaced::BeginExtraTurn(players), Rewrite::SkipExtraTurn) => {
                vec![self.skipped_extra_turn(players)]
            }
            (
                Replaced::Damage(_)
                | Replaced::DamageTo(_)
                | Replaced::DamageToThis
                | Replaced::NoncombatDamageToThis,
                _,
            ) if let Some(clauses) = self.damage_replaced(&this, replaces, rewrite) => clauses,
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
                | Replaced::OtherDies(_)
                | Replaced::Enters { .. }
                | Replaced::EntersPlayed(_)
                | Replaced::EntersNotCastFromHand(_)
                | Replaced::EntersFor { .. }
                | Replaced::EntersFromExile(_)
                | Replaced::Discarded
                | Replaced::DiscardedByOpponent
                | Replaced::ControllerDiscardsByOpponent
                | Replaced::ControllerDiscardsByEffect
                | Replaced::ThisPutInto(_)
                | Replaced::ThisEntersUnpaid
                | Replaced::ThisDies
                | Replaced::ThisLeaves
                | Replaced::Learn
                | Replaced::Planeswalk
                | Replaced::Destroyed(_)
                | Replaced::DestroyedMatching(_)
                | Replaced::NextEnter(_)
                | Replaced::BeginStep(_)
                | Replaced::BeginTurn
                | Replaced::BeginExtraTurn(_)
                | Replaced::ThisUntapsInUntapStep
                | Replaced::UntapsInUntapStep(_)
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
                | Replaced::GainLifeByOwnSpellOrAbility
                | Replaced::GainLife(_)
                | Replaced::LosingGame(_)
                | Replaced::LifeReducedToZeroOrLess
                | Replaced::LoseLife(_)
                | Replaced::RadiationLoss
                | Replaced::CoinFlips { .. }
                | Replaced::Explore(_)
                | Replaced::Connive(_)
                | Replaced::Proliferate(_)
                | Replaced::Surveil(_)
                | Replaced::Scry(_)
                | Replaced::SearchLibrary(_)
                | Replaced::CounteredByYou
                | Replaced::VillainousChoice(_)
                | Replaced::CopySpell(_)
                | Replaced::RollDie(_)
                | Replaced::Counters { .. },
                Rewrite::None
                | Rewrite::ToZone(_)
                | Rewrite::EntersTappedAndAttacking
                | Rewrite::ToZoneWithCounter(..)
                | Rewrite::ToZoneWithCounters(..)
                | Rewrite::ExileLinked
                | Rewrite::ExileThenTrigger(_)
                | Rewrite::ExileUntilNextEndStep(_)
                | Rewrite::MaySkipTurnToUntap
                | Rewrite::SkipExtraTurn
                | Rewrite::SplitOpponentDraw
                | Rewrite::DrawFromBottom
                | Rewrite::ExileAndTakeTurn
                | Rewrite::RemoveCounterToUntap(_)
                | Rewrite::RemoveAllCountersInsteadOfUntapping(_)
                | Rewrite::Instead
                | Rewrite::MaySkipStepForLife(_)
                | Rewrite::ToHandRevealedUnplayable
                | Rewrite::MayInstead
                | Rewrite::ToLibraryBottom
                | Rewrite::MayToLibraryTop
                | Rewrite::Also
                | Rewrite::ExileSourceAndSetLife(_)
                | Rewrite::TransformAndSetLifeOrLose(_)
                | Rewrite::DrawInstead
                | Rewrite::LoseThatMuchLife
                | Rewrite::GainNoLife
                | Rewrite::GainThatMuchLife
                | Rewrite::OneThenChangeRule
                | Rewrite::Dredge(_)
                | Rewrite::Multiply(_)
                | Rewrite::PlusAmount(_)
                | Rewrite::AtLeast(_)
                | Rewrite::PreventCounted(_)
                | Rewrite::PreventCountedPerSource(_)
                | Rewrite::MayPreventCounted(_)
                | Rewrite::Plus(_)
                | Rewrite::PlusToken(_)
                | Rewrite::PlusTokenTo(..)
                | Rewrite::PlusTokenEach(_)
                | Rewrite::ReplaceWithTokens(_)
                | Rewrite::EntersUntapped
                | Rewrite::WinFlips
                | Rewrite::FlipTwoIgnoreOne
                | Rewrite::AdditionalVillainousChoice
                | Rewrite::ExtraSpellCopy
                | Rewrite::ExtraDieIgnoreLowest
                | Rewrite::ExtraDieChooseIgnored
                | Rewrite::AdjustDie { .. }
                | Rewrite::PaidRerollOnce(_)
                | Rewrite::ExchangeDieWithBasePt { .. }
                | Rewrite::ExtraPlanarDie
                | Rewrite::AttachToChosenPlayer
                | Rewrite::BecomeCopyOf { .. }
                | Rewrite::ScryFirst(_)
                | Rewrite::ExploreTwice
                | Rewrite::DrawFirst(_)
                | Rewrite::Madness
                | Rewrite::DealtTo(_)
                | Rewrite::DealtToItsController
                | Rewrite::RedirectNext { .. }
                | Rewrite::RedirectNextEvent { .. }
                | Rewrite::RedirectAllFrom { .. }
                | Rewrite::RedirectNextToController { .. }
                | Rewrite::RedirectAllToController
                | Rewrite::DealtToPlayer(_)
                | Rewrite::AlsoDealtToController
                | Rewrite::RemoveCountersInstead(_)
                | Rewrite::MayBeDealtToYou
                | Rewrite::SetDamage(_)
                | Rewrite::MultiplyNext { .. }
                | Rewrite::PreventAll
                | Rewrite::PreventAndAddCounters(_)
                | Rewrite::PreventAndPutCounter(_)
                | Rewrite::PreventAndRemoveOneCounter(_)
                | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
                | Rewrite::InsteadDamagedPlayerMills
                | Rewrite::InsteadDamagedPlayerExiles
                | Rewrite::CountersOnThisAndDamagedPlayerMills(_)
                | Rewrite::DestroyInsteadOnce
                | Rewrite::InsteadSacrificePermanents
                | Rewrite::DealAndClearPriorDamage
                | Rewrite::PreventAndRemoveCounters(..)
                | Rewrite::PreventAndRemoveUpTo(_)
                | Rewrite::PreventOnePerCounterRemoved(_)
                | Rewrite::PreventRemoveAndCreateTokens(..)
                | Rewrite::PreventRemoveAndDistribute { .. }
                | Rewrite::PreventAndTrigger(_)
                | Rewrite::PreventAndMill(_)
                | Rewrite::MayCreateInstead(_)
                | Rewrite::FirstTokensAsChosenCopies(_)
                | Rewrite::CreateInstead(_)
                | Rewrite::PreventAndMillTimes { .. }
                | Rewrite::PreventAndBothDrawHalf
                | Rewrite::PreventAndSourceControllerDraws
                | Rewrite::PreventAndGiveToOpponent
                | Rewrite::Regenerate
                | Rewrite::PreventHalfRoundedUp
                | Rewrite::PreventAndExileTop
                | Rewrite::ExileGraveyardOrLose
                | Rewrite::PreventAndExileFromGraveyard
                | Rewrite::EntersUnder(_)
                | Rewrite::PreventAndGainLife
                | Rewrite::PreventAndAddCountersToDamaged(_)
                | Rewrite::PreventAndCreateTokens(_)
                | Rewrite::PreventAndShuffleIntoLibrary
                | Rewrite::ExileAndMayPlayFree
                | Rewrite::LeaveOneLoyalty
                | Rewrite::Prevent(_)
                | Rewrite::PreventAllBut(_)
                | Rewrite::PreventAllIfAtMost(_)
                | Rewrite::AtMost(_)
                | Rewrite::DealtToSourceController
                | Rewrite::PreventAllIfSharesColor
                | Rewrite::CreateUnder(_)
                | Rewrite::HalveRoundedDown
                | Rewrite::EnterAsCopyOf(_)
                | Rewrite::DamageLifeFloor(_)
                | Rewrite::Minus(_)
                | Rewrite::AsCounters(_)
                | Rewrite::AsCountersOnThis(_)
                | Rewrite::SearchTop(_)
                | Rewrite::MayRevealToLibraryTop
                | Rewrite::EffectDiscardToTop
                | Rewrite::RevealAndPutOnBottom
                | Rewrite::RevealAndShuffleIntoLibrary
                | Rewrite::ShuffleIntoLibrary
                | Rewrite::MayCreateCopiesOf(_)
                | Rewrite::ReturnToBattlefield
                | Rewrite::OrderPlanarTopTwo
                | Rewrite::ThenSacrifice(_),
            ) => self.body(ability.body()),
        };
        self.conditioned(ability, &mut clauses);
        clauses
    }
}
