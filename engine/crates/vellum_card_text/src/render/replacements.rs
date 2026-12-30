//! The template of a replacement effect's clauses ([`Replacement`]), such as "this land
//! enters tapped".

mod as_enters;
mod entering_attached;
pub(in crate::render) use as_enters::choose_together;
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
use crate::continuous::{ChosenKind, Duration, Replaced, Replacement, Rewrite};
use crate::effect::Players;
use crate::filter::Filter;
use crate::ids::Zone;

mod count;
mod counters;
mod happening;
mod unless;
pub(super) use count::Count;
use happening::{card_type_among, creature_type_among, shuffled_instead, would_die};
pub(super) use happening::{lasting_tokens, replacement_destination};

impl Ctx {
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
                | Rewrite::ExtraDieIgnoreLowest,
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
                let mut text = self.each_enters_with_counters(*objects, kind, *n);
                if let Some(rest) = text.strip_prefix("each ") {
                    if let Some((subj, tail)) = rest.split_once(" enters with ") {
                        text = format!(
                            "each {subj} that wasn't cast from your hand enters with {tail}"
                        );
                    }
                } else if let Some((subj, tail)) = text.split_once(" enters with ") {
                    text = format!("{subj} that wasn't cast from your hand enters with {tail}");
                }
                vec![text]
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
                vec![format!("{counters} and with {kw}")]
            }
            (Replaced::Enters { objects, .. }, Rewrite::WithEachCounterKindOn(source)) => {
                vec![self.others_enter_with_each_kind_on(*objects, source)]
            }
            // The definition check refuses these outside their expected replacement event.
            (
                _,
                Rewrite::EntersWithCountersAs(..)
                | Rewrite::EntersWithCountersAnd(..)
                | Rewrite::WithEachCounterKindOn(_),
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
            (_, Rewrite::ChooseSharedCardType(n)) => {
                vec![super::chosen::shared_type_as_enters(&this, n)]
            }
            (Replaced::ThisTransforms, rewrite) => self.as_transforms(&this, rewrite, ability),
            (_, Rewrite::Choose(kind @ (ChosenKind::Anchor | ChosenKind::WordOfEach), _)) => {
                let words = self.face.map_or(&[][..], |face| face.anchors);
                vec![super::chosen::of_words(&this, kind, words)]
            }
            (_, Rewrite::Choose(ChosenKind::Color, None)) if self.chooses_color_word() => {
                vec![format!("as {this} enters, choose a color word")]
            }
            (_, Rewrite::Choose(kind, None)) => vec![super::chosen::as_enters(&this, kind)],
            (_, Rewrite::Choose(ChosenKind::Color, Some(&Filter::Not(&Filter::ColorWords(w))))) => {
                vec![super::chosen::as_enters_other_than(&this, w.printed())]
            }
            // "As this enchantment enters, choose black or red".
            (_, Rewrite::Choose(ChosenKind::Color, Some(&Filter::ColorWords(w)))) => {
                let colors = super::chosen::one_of_colors(w.printed());
                vec![format!("as {this} enters, choose {colors}")]
            }
            (_, Rewrite::ChooseNamesWithOpponent { among }) => {
                let name = self.card_name_among(&among);
                vec![format!(
                    "as {this} enters, you and an opponent each choose {name}"
                )]
            }
            (_, Rewrite::ChooseByOpponent(kind)) => {
                vec![super::chosen::as_enters_of_opponent(&this, kind)]
            }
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
            // "As this land enters, choose Elemental, Elf, or Goblin".
            (
                _,
                Rewrite::Choose(ChosenKind::CreatureType | ChosenKind::BasicLandType, Some(among)),
            ) => {
                vec![format!(
                    "as {this} enters, choose {}",
                    creature_type_among(among)
                )]
            }
            // "As this creature enters, choose a nonland card name", as Meddling Mage says.
            (_, Rewrite::Choose(_, Some(among))) => {
                let name = self.card_name_among(among);
                vec![format!("as {this} enters, choose {name}")]
            }
            (_, Rewrite::EntersUnless { cost, may }) => self.enters_unless(&this, cost, may),
            (Replaced::ThisTurnedFaceUp, Rewrite::EnterAsCopy { of, except, .. }) => {
                self.turned_up_as_copy("is turned face up", *of, except)
            }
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
            (_, Rewrite::EnterAsCopyGaining { of, except, unless }) => {
                vec![self.copy_gaining(*of, except, unless)]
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
            (Replaced::ThisDies, Rewrite::ToZoneWithCounters(Zone::Exile, kind, n)) => {
                let counters = super::arrival::render_counters(kind, n);
                vec![format!(
                    "if {this} would die, instead exile it with {counters} on it"
                )]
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
            (Replaced::ThisDies, Rewrite::ToZone(instead)) => vec![would_die(&this, instead)],
            (Replaced::ThisDies, Rewrite::ToLibraryBottom) => vec![format!(
                "if {this} would die, put it on the bottom of its owner's library instead"
            )],
            (Replaced::ThisDies, Rewrite::MayToLibraryTop) => vec![format!(
                "if {this} would be put into a graveyard, you may put it on top of its owner's \
                 library instead"
            )],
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
            (Replaced::Draw(players, draws), Rewrite::Instead | Rewrite::MayInstead) => {
                return self.replaced_draw(ability, players, draws);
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
                vec![self.doubles_all_damage(*matching, n).unwrap_or_else(|| {
                    self.replaced_damage(*matching, super::prevention::Dealt::Times(n))
                })]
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
            (Replaced::Damage(matching), rewrite) if rewrite.prevents_counted() => {
                vec![self.counted_prevention(*matching, rewrite)]
            }
            (Replaced::Damage(matching), Rewrite::PreventAllBut(n)) => {
                vec![self.replaced_damage(*matching, super::prevention::Dealt::AllButPrevented(n))]
            }
            (Replaced::Damage(matching), Rewrite::PreventHalfRoundedUp) => {
                vec![self.half_prevented(*matching)]
            }
            (Replaced::Damage(matching), Rewrite::PreventAndExileFromGraveyard) => {
                self.prevented_to_exile_from_graveyard(*matching)
            }
            (Replaced::Damage(matching), Rewrite::ExileGraveyardOrLose) => {
                self.exiled_from_graveyard_or_lost(*matching)
            }
            (Replaced::Damage(matching), _)
                if let Some(clauses) = self.prevented_and_then(*matching, rewrite) =>
            {
                clauses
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
            (Replaced::Damage(matching), Rewrite::AsCountersOnThis(kind)) => {
                vec![self.damage_as_counters_on_this(*matching, kind)]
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
                self.prevented_to_remove_counted(kind, then)
            }
            (Replaced::DamageToThis, Rewrite::PreventRemoveAndDistribute { remove, give }) => {
                vec![self.prevented_to_distribute(remove, give)]
            }
            (Replaced::DamageToThis, Rewrite::PreventAndRemoveUpTo(kind)) => {
                vec![self.prevented_to_remove(kind, None)]
            }
            (Replaced::DamageToThis, Rewrite::PreventRemoveAndCreateTokens(kind, token)) => {
                vec![self.prevented_to_remove(kind, Some(token.0))]
            }
            (Replaced::DamageToThis, Rewrite::PreventAndSourceControllerDraws) => {
                super::prevention::source_controller_draws(&this)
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
                | Replaced::OtherDies(_)
                | Replaced::Enters { .. }
                | Replaced::EntersNotCastFromHand(_)
                | Replaced::Discarded
                | Replaced::DiscardedByOpponent
                | Replaced::ControllerDiscardsByOpponent
                | Replaced::ControllerDiscardsByEffect
                | Replaced::ThisPutInto(_)
                | Replaced::ThisDies
                | Replaced::Learn
                | Replaced::Destroyed(_)
                | Replaced::DestroyedMatching(_)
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
                | Replaced::RollDie(_)
                | Replaced::Counters { .. },
                Rewrite::None
                | Rewrite::ToZone(_)
                | Rewrite::EntersTappedAndAttacking
                | Rewrite::ToZoneWithCounter(..)
                | Rewrite::ToZoneWithCounters(..)
                | Rewrite::ExileLinked
                | Rewrite::ExileThenTrigger(_)
                | Rewrite::MaySkipTurnToUntap
                | Rewrite::SkipExtraTurn
                | Rewrite::SplitOpponentDraw
                | Rewrite::ExileAndTakeTurn
                | Rewrite::RemoveCounterToUntap(_)
                | Rewrite::Instead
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
                | Rewrite::ExtraDieIgnoreLowest
                | Rewrite::AttachToChosenPlayer
                | Rewrite::BecomeCopyOf { .. }
                | Rewrite::ScryFirst(_)
                | Rewrite::ExploreTwice
                | Rewrite::DrawFirst(_)
                | Rewrite::Madness
                | Rewrite::DealtTo(_)
                | Rewrite::RedirectNext { .. }
                | Rewrite::RedirectNextEvent { .. }
                | Rewrite::RedirectAllFrom { .. }
                | Rewrite::RedirectNextToController
                | Rewrite::MayBeDealtToYou
                | Rewrite::SetDamage(_)
                | Rewrite::MultiplyNext { .. }
                | Rewrite::PreventAll
                | Rewrite::PreventAndAddCounters(_)
                | Rewrite::PreventAndPutCounter(_)
                | Rewrite::PreventAndRemoveOneCounter(_)
                | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
                | Rewrite::InsteadDamagedPlayerMills
                | Rewrite::CountersOnThisAndDamagedPlayerMills(_)
                | Rewrite::DestroyInsteadOnce
                | Rewrite::InsteadSacrificePermanents
                | Rewrite::DealAndClearPriorDamage
                | Rewrite::PreventAndRemoveCounters(..)
                | Rewrite::PreventAndRemoveUpTo(_)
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
                | Rewrite::Regenerate
                | Rewrite::PreventHalfRoundedUp
                | Rewrite::PreventAndExileTop
                | Rewrite::ExileGraveyardOrLose
                | Rewrite::PreventAndExileFromGraveyard
                | Rewrite::EntersUnder(_)
                | Rewrite::PreventAndGainLife
                | Rewrite::PreventAndAddCountersToDamaged(_)
                | Rewrite::PreventAndCreateTokens(_)
                | Rewrite::ExileAndMayPlayFree
                | Rewrite::LeaveOneLoyalty
                | Rewrite::Prevent(_)
                | Rewrite::PreventAllBut(_)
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
            // "As long as this Equipment is attached to a creature, the first time you would create
            // one or more tokens each turn" does too.
            if matches!(replaces, Replaced::AllLoyaltyFromDamage(_))
                || matches!(rewrite, Rewrite::MayCreateCopiesOf(_))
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
}
