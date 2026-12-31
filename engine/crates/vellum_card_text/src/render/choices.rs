//! Templates for the choices of [`ChoiceEffect`]: one made in secret, and one permanent for each
//! player with what happens to them, a token to create, or a counter put or removed.

mod moves;
mod put_tapped;

use super::Ctx;
use super::choice_piles::is_land;
use super::filters::Kind;
use super::guesses;
use super::reveal_capped::GREATEST_EXILED;
use super::turns::{bidding, redistributing};
use super::words::{list, number, types, with_article};
use crate::characteristics::Types;
use crate::counter::CounterKind;
use crate::effect::{
    Amount, Arrival, ChoiceEffect, Comparison, Condition, CounterChoice, Effect, Found, LeftRight,
    Objects, Players, Recipients,
};
use crate::filter::Filter;
use crate::ids::{Zone, ZoneSet};
use crate::index::ExceptIx;

impl Ctx {
    /// "Then secretly choose Human, Merfolk, or Goblin", or "for each player, choose up to one
    /// nonbasic land that player controls", or "create your choice of a Blood token, a Clue token,
    /// or a Food token".
    pub(super) fn choice(&mut self, choice: &ChoiceEffect) -> String {
        match choice {
            c @ (ChoiceEffect::ChooseOneOfEach { .. }
            | ChoiceEffect::NameCardOpponentGuessesInHand { .. }
            | ChoiceEffect::FlipUntilLossOrStop { .. }
            | ChoiceEffect::VoteForOne { .. }
            | ChoiceEffect::VoteForCards { .. }
            | ChoiceEffect::LookThenOffer { .. }
            | ChoiceEffect::TemptWithTokens { .. }
            | ChoiceEffect::SecretCreatureVote
            | ChoiceEffect::SecretCreaturePair
            | ChoiceEffect::SecretPlayerVote { .. }
            | ChoiceEffect::SecretVoteForPlayers { .. }
            | ChoiceEffect::SecretVoteForCreatures { .. }
            | ChoiceEffect::SecretBinary { .. }
            | ChoiceEffect::CollectOptions { .. }
            | ChoiceEffect::OfferTokensTogether { .. }
            | ChoiceEffect::WithOpponent { .. }
            | ChoiceEffect::Counters(
                CounterChoice::PutChosenCounterKind { .. }
                | CounterChoice::MoveChosenCounters { .. }
                | CounterChoice::SpreadChosenKind { .. }
                | CounterChoice::SubstituteEachKind { .. },
            )) => self.later_choice(c),
            ChoiceEffect::Joint(joint) => self.joint(joint),
            ChoiceEffect::ChooseLetter(then) => self.choose_letter(then),
            ChoiceEffect::PlaceSticker { on, spec, then, .. } => {
                self.place_sticker(*on, spec, then)
            }
            c @ (ChoiceEffect::KeepAmountSacrificeRest { .. }
            | ChoiceEffect::KeepInHandDiscardRest { .. }
            | ChoiceEffect::ChooseParty(_)
            | ChoiceEffect::ExchangeChosenControl { .. }
            | ChoiceEffect::CreateCopiesForControllers { .. }
            | ChoiceEffect::CreateCopyOfOne { .. }
            | ChoiceEffect::ExilePiles { .. }
            | ChoiceEffect::MayCopyCardThatLeft { .. }
            | ChoiceEffect::ExileThroughValue { .. }
            | ChoiceEffect::CastWithinOrHand { .. }
            | ChoiceEffect::CastCounteredInExile
            | ChoiceEffect::DistinctByOpponents(_)
            | ChoiceEffect::DistinctByOpponentsAmong { .. }
            | ChoiceEffect::EachChoosesUnchosenOfOthers(_)
            | ChoiceEffect::EachChoosesCreatureTypeThenCards
            | ChoiceEffect::PayItsReducedManaCostOrSacrifice { .. }
            | ChoiceEffect::EachChoosesOwn { .. }
            | ChoiceEffect::EachMayChoosePermanent(_)
            | ChoiceEffect::ExilePair(..)
            | ChoiceEffect::PhaseOutUnchosen { .. }
            | ChoiceEffect::DiscardOrSacrifice { .. }
            | ChoiceEffect::PayItsManaCostOrSacrifice { .. }
            | ChoiceEffect::SacrificeFromHitThenReveal
            | ChoiceEffect::KeepSharingWithChosen
            | ChoiceEffect::UnlessSacrifices { .. }
            | ChoiceEffect::ControllersMayHaveYouDraw { .. }) => self.kept_or_copied(c),
            ChoiceEffect::ChooseColors => "choose one or more colors".to_owned(),
            &ChoiceEffect::ChoosePermanentColorForMana(players) => {
                let who = self.player(players);
                let verb = if players == Players::You {
                    "control"
                } else {
                    "controls"
                };
                format!("choose a color of a permanent {who} {verb}. Add one mana of that color")
            }
            ChoiceEffect::ChooseSecretly { among, .. } => {
                let names: Vec<String> = (among.iter()).map(|s| s.name().to_owned()).collect();
                format!("then secretly choose {}", list(&names, "or"))
            }
            ChoiceEffect::RememberOpponentSecretly => "secretly choose an opponent".to_owned(),
            &ChoiceEffect::ChooseForEachPlayer { players, among, .. } => {
                self.up_to_one_of_each(players, among, "choose")
            }
            &ChoiceEffect::ChooseAcrossPlayers {
                players: _,
                tap,
                each,
                among,
            } => {
                let tapped = self.noun(*tap, Kind::Permanent).plural(Kind::Permanent);
                let chosen = self.noun(*among, Kind::Permanent).plural(Kind::Permanent);
                format!(
                    "each player may tap any number of untapped {tapped} they control. For each \
                     creature tapped this way, that player chooses up to {} {chosen}",
                    number(each)
                )
            }
            ChoiceEffect::NoteUnnotedCreatureType => format!(
                "note a creature type that hasn't been noted for {}",
                self.this
            ),
            &ChoiceEffect::NoteUnnotedTypeOf(objects) => self.note_type_of(objects),
            &ChoiceEffect::ChooseOneForEachPlayer { players, among, .. } => {
                self.plural = true;
                (self.up_to_one_of_each(players, among, "choose")).replace("up to one", "a")
            }
            &ChoiceEffect::SeparatePermanents { whose, among, .. } => {
                let kind = Kind::Permanent;
                let what = self.noun(among, kind).plural(kind);
                let who = self.player(whose);
                format!("separate all {what} {who} controls into two piles")
            }
            &ChoiceEffect::EachPlayerChoosesOneOfEach {
                players,
                zone,
                among,
                ..
            } => self.each_player_chooses(players, zone, among),
            &ChoiceEffect::SeparateEachChosenByOpponent { among } => {
                self.separated_for_opponents(among)
            }
            &ChoiceEffect::LeftRight(instruction) => {
                let said = self.left_right(instruction);
                if matches!(instruction, LeftRight::LabelAttackers { .. }) {
                    format!("{said}\"")
                } else {
                    said
                }
            }
            &ChoiceEffect::AddManaCostOf(objects) => {
                format!(
                    "add mana equal to {} mana cost",
                    self.objects_possessive(objects)
                )
            }
            &ChoiceEffect::ClaimFromNext { left, among } => {
                let way = if left { "to the left" } else { "to the right" };
                self.claimed_from_next(among, way, "that direction")
                    .join(". ")
            }
            &ChoiceEffect::EachChoosesByType { types, of } => self.each_chooses_by_type(types, *of),
            &ChoiceEffect::RotateNonlands(left) => {
                self.rotated_nonlands(if left { "to the left" } else { "to the right" })
            }
            &ChoiceEffect::EachTakesFromRight { filter } => {
                let kind = Kind::Permanent;
                let what = self.noun(filter, kind).indefinite(kind);
                self.plural = true;
                format!(
                    "each player gains control of {what} of your choice controlled by the player \
                     to their right"
                )
            }
            &ChoiceEffect::ControlAtRandom(objects) => {
                let each = self.each_of(objects);
                self.plural = true;
                format!(
                    "for {each}, choose a player at random. Then each player gains control of \
                     each permanent for which they were chosen"
                )
            }
            &ChoiceEffect::OpponentAtRandom {
                not_attacked_last_combat: spared,
            } => self.opponent_at_random(spared),
            &ChoiceEffect::OtherOpponentAtRandom => {
                "choose another one of your opponents at random".to_owned()
            }
            &ChoiceEffect::PlayerAtRandom => "choose a player at random".to_owned(),
            &ChoiceEffect::AddOneCounterEach(among) => {
                let each = self.each_of(crate::effect::build::permanents(among));
                format!(
                    "for {each}, choose a counter on it. You may put an additional counter of \
                     that kind on that permanent"
                )
            }
            &ChoiceEffect::ChooseWithMostLife(among) => self.one_with_most_life(among),
            &ChoiceEffect::ChooseSource(among) => {
                let kind = super::filters::Kind::Source;
                format!("choose {}", self.noun(*among, kind).indefinite(kind))
            }
            &ChoiceEffect::DealHalfOfSpellsDamage { spells } => {
                let spells = self
                    .noun(*spells, super::filters::Kind::Spell)
                    .plural(super::filters::Kind::Spell);
                let this = self.this_word();
                format!(
                    "choose a player who cast one or more {spells} this turn. {this} deals damage to \
                     that player equal to half the damage dealt by one of those {spells} this turn, \
                     rounded down"
                )
            }
            &ChoiceEffect::DealDamageToCreatureOrPlayer { amount } => {
                let amt = self.amount(amount);
                let this = self.this_word();
                if matches!(amount, Amount::Fixed(_)) {
                    format!("{this} deals {amt} damage to a creature or player")
                } else {
                    format!("{this} deals damage equal to {amt} to a creature or player")
                }
            }
            &ChoiceEffect::DistributeControlToOpponents(objects) => self.dealt_control(objects),
            &ChoiceEffect::SeparatePermanentsRandom { piles, among } => {
                let kind = Kind::Permanent;
                let what = self.noun(among, kind).plural(kind);
                let piles = super::words::number(piles);
                format!(
                    "starting with you, each player separates all {what} they control into {piles} \
                     piles. Then each player chooses one of their piles at random and sacrifices \
                     those permanents"
                )
            }
            &ChoiceEffect::SeparateObjects {
                separator,
                chooser,
                chosen_zone,
                chosen_under_chooser,
                other_zone,
                ..
            } => self.separate_objects(
                (separator, chooser),
                (chosen_zone, chosen_under_chooser, other_zone),
            ),
            &ChoiceEffect::ChooseCardInEachGraveyard { players, among, .. } => {
                let who = if players == Players::EachOpponent {
                    "opponent"
                } else {
                    "player"
                };
                let card = self
                    .noun(among, Kind::Card(None))
                    .singular(Kind::Card(None));
                let card = with_article(&card);
                format!("for each {who}, choose {card} in that player's graveyard")
            }
            ChoiceEffect::ChooseOwnedFrom { .. } => self.choose_owned(choice),
            &ChoiceEffect::AttachToEach {
                recipients,
                from,
                filter,
            } => self.attach_to_each(recipients, from, filter),
            &ChoiceEffect::ChooseUntilUnpaid {
                chooser,
                among,
                cost,
            } => {
                let who = self.player(chooser);
                let again = if who.contains("opponent") {
                    "that opponent"
                } else {
                    "that player"
                };
                let what = match among {
                    Objects::InZoneOf {
                        zone,
                        players,
                        filter,
                    } => {
                        let card = self
                            .noun(filter, Kind::Card(None))
                            .singular(Kind::Card(None));
                        format!(
                            "{} in {} {}",
                            with_article(&card),
                            self.possessive(*players),
                            super::words::zone_name(zone)
                        )
                    }
                    other => self.objects(other),
                };
                format!(
                    "{who} chooses {what}. You may pay {}. If you do, repeat this process except \
                     {again} can't choose a card already chosen for {}",
                    super::words::mana_text(cost),
                    self.this_word()
                )
            }
            ChoiceEffect::CreateOneOf { tokens } => {
                let one = |token| self.created_tokens(token, Amount::Fixed(1), Arrival::NONE);
                let tokens: Vec<String> = tokens.iter().copied().map(one).collect();
                format!("create your choice of {}", list(&tokens, "or"))
            }
            &ChoiceEffect::ModifyOneOf {
                objects, options, ..
            } => self.modify_one_of(objects, options),
            &ChoiceEffect::ReturnEitherFace(objects) => {
                let returned = self.return_to_battlefield(objects, false, None).join(", ");
                let there = "to the battlefield";
                returned.replacen(there, &format!("{there} face up or face down"), 1)
            }
            // "That player returns a creature card from their graveyard to the battlefield."
            &ChoiceEffect::ReturnOneOf {
                player,
                among:
                    Objects::InZoneOf {
                        zone: crate::Zone::Graveyard,
                        filter,
                        ..
                    },
            } => {
                let kind = super::filters::Kind::Card(None);
                let card = self.noun(filter, kind).indefinite(kind);
                self.clause(player, ("return", "returns"), |_| {
                    let own = if player == Players::You {
                        "your"
                    } else {
                        "their"
                    };
                    format!("{card} from {own} graveyard to the battlefield")
                })
            }
            &ChoiceEffect::ReturnByPermanentType { player } => {
                let owner = self.possessive(player);
                self.clause(player, ("return", "returns"), |_| {
                    format!("up to one card of that type from {owner} graveyard to the battlefield")
                })
                .replacen("return", "for each permanent type, return", 1)
            }
            &ChoiceEffect::ReturnWithinPower { among, most } => {
                let (other, cards) = match among {
                    Objects::Other(cards) => ("other ", *cards),
                    cards => ("", cards),
                };
                let most = if self.where_x && self.says_x(most) {
                    "X".to_owned()
                } else {
                    self.amount(most)
                };
                let cards = self.objects(cards);
                let cards = cards.strip_prefix("all ").unwrap_or(&cards);
                let cards = cards.replacen(
                    " in your graveyard",
                    &format!(" with total power {most} or less from your graveyard"),
                    1,
                );
                format!("return any number of {other}{cards} to the battlefield")
            }
            &ChoiceEffect::ReturnOneOf { player, among } => {
                // "The exiled cards": what the ability carries while it lasts.
                let cards = if among == Objects::Carried {
                    "the exiled cards".to_owned()
                } else {
                    self.objects(among)
                };
                self.clause(player, ("return", "returns"), |_| {
                    let own = if player == Players::You {
                        "you"
                    } else {
                        "they"
                    };
                    format!("one of {cards} {own} own to the battlefield")
                })
            }
            ChoiceEffect::ChooseUnchosenCardCopy(names) => {
                let names: Vec<String> = names.iter().map(|&name| name.to_owned()).collect();
                format!(
                    "choose a card name that hasn't been chosen from among {}. Create a copy of \
                     the card with the chosen name. You may cast the copy",
                    list(&names, "and")
                )
            }
            &ChoiceEffect::SacrificeInChosenOrder { players, filters } => {
                let types = filters
                    .iter()
                    .fold(Types::NONE, |all, filter| match filter {
                        Filter::Types(one) => all.union(*one),
                        _ => all,
                    });
                super::ordered_sacrifice::sacrifices_in_order(&self.player(players), types)
            }
            &ChoiceEffect::Counters(CounterChoice::PutCounterSacrificeRest {
                players,
                among,
                kind,
            }) => self.counter_and_rest(players, among, kind),
            &ChoiceEffect::Counters(CounterChoice::PutEachKindAmong { among, onto }) => {
                let among = self.counted_objects(among);
                // "Either of those tokens", of the two just created.
                let onto = if onto == Objects::Those {
                    "those tokens".to_owned()
                } else {
                    self.objects(onto)
                };
                format!(
                    "for each kind of counter among {among}, put a counter of that kind on either \
                     of {onto}"
                )
            }
            &ChoiceEffect::Counters(CounterChoice::AddCountersOfChoice { objects, options }) => {
                self.add_counters_of_choice(objects, options)
            }
            ChoiceEffect::FlipCoinsRange(flips) => self.flip_coins(flips),
            &ChoiceEffect::Counters(CounterChoice::RemoveAnyCountersAmong { among, kind }) => {
                self.counters_from_among(among, kind)
            }
            &ChoiceEffect::Counters(CounterChoice::RemoveUpToAmong { among, kind, max }) => {
                let among = self.several(among, false);
                self.plural = false;
                let max = super::words::number(max);
                let kind = kind.name();
                format!("you may remove up to {max} {kind} counters from among {among}")
            }
            &ChoiceEffect::Counters(CounterChoice::RemoveAnyKindsAmong { among }) => {
                let among = if matches!(among, Objects::Target(_)) {
                    let target = self.objects(among);
                    self.plural = false;
                    target
                } else {
                    let several = self.several(among, false);
                    self.plural = false;
                    format!("among {several}")
                };
                format!("remove any number of counters from {among}")
            }
            &ChoiceEffect::Counters(CounterChoice::MoveCountersAmong { from, to, kind }) => {
                let from = self.several(from, false);
                self.plural = false;
                let to = self.objects(to);
                let kind = kind.name();
                format!("move any number of {kind} counters from {from} onto {to}")
            }
            &ChoiceEffect::Counters(CounterChoice::DistributeMovedCounters { from, to, kind }) => {
                self.distributes_moved(from, to, kind)
            }
            &ChoiceEffect::FlipCoinEachPlayer { players } => self.coin_each_player(players),
            &ChoiceEffect::Counters(CounterChoice::DuplicateCounterKind { to }) => {
                self.duplicate_counter_kind(to)
            }
            &ChoiceEffect::Counters(CounterChoice::AddOrRemoveCounterKind { to }) => {
                self.add_or_remove_counter_kind(to)
            }
            ChoiceEffect::Counters(CounterChoice::TimeTravel(Players::You)) => {
                "time travel".to_owned()
            }
            &ChoiceEffect::Counters(CounterChoice::TimeTravel(players)) => {
                format!("{} time travels", self.player(players))
            }
            ChoiceEffect::FlipUntilLoss => {
                self.flipped_until_loss = true;
                "flip a coin until you lose a flip".to_owned()
            }
            &ChoiceEffect::FlipCoinForEach { among } => self.coin_for_each(among),
            &ChoiceEffect::RollGroup(crate::effect::GroupRoll {
                players,
                count,
                sides,
                bonus,
                highest_only,
                then,
            }) => self.roll_group(players, (count, sides, highest_only), bonus, then),
            &ChoiceEffect::ResultTable(results) => self.result_rows(results),
            &ChoiceEffect::RollToVisit(players) => self.roll_to_visit(players),
            &ChoiceEffect::ClaimPrize(prize) => self.claim_prize(prize),
            &ChoiceEffect::StoreRollResults {
                object,
                sides,
                count,
            } => self.store_rolls(object, count, sides),
            &ChoiceEffect::RerollStoredResults(object) => self.reroll_stored(object),
            &ChoiceEffect::AssignPair { first, other } => self.assign_pair(first, other),
            ChoiceEffect::FlipForOpponents { won, lost } => self.flip_for_opponents(won, lost),
            ChoiceEffect::FlipPair {
                both_heads,
                both_tails,
            } => self.flip_pair(both_heads, both_tails),
            &ChoiceEffect::KeepInGraveyardExileRest { players, keep } => self.keeps(players, keep),
            &ChoiceEffect::ExileOneOfOwn { player, zones } => self.exiles_own(player, zones),
            &ChoiceEffect::PutTappedFromEither {
                player,
                filter,
                zones,
            } => self.puts_tapped_from_either(player, filter, zones),
            &ChoiceEffect::RevealForDestroyed { matching } => self.reveals_for_destroyed(matching),
            &ChoiceEffect::Linked(linked) => self.linked(linked),
            &ChoiceEffect::SacrificeByFilters { players, filters } => {
                self.sacrifices_by_filters(players, filters)
            }
            &ChoiceEffect::ChooseByTypeSacrificeRest {
                players,
                choose_from,
                among,
                types,
            } => self.choose_by_type(players, choose_from, among, types),
            &ChoiceEffect::DealDividedDamage {
                from,
                among,
                chooser,
                amount,
            } => {
                let from = self.objects(from);
                let amount = self.amount(amount);
                let chooser = self.player(chooser);
                let among = self.objects(among);
                format!(
                    "{from} deals damage equal to {amount} divided as {chooser} chooses among \
                     any number of {among}"
                )
            }
            &ChoiceEffect::MayRevealAnyNumberFromHand { filter } => {
                let cards = self.noun(filter, Kind::Card(None)).plural(Kind::Card(None));
                format!("you may reveal X {cards} in your hand")
            }
            &ChoiceEffect::RevealHandAndTopChooseBottom { player } => {
                let who = self.player(player);
                let poss = self.possessive(player);
                format!(
                    "{who} reveals {poss} hand and the top card of {poss} library. you choose \
                     a card revealed this way. that player puts the chosen card on the bottom of \
                     {poss} library"
                )
            }
            &ChoiceEffect::OneOfBy {
                player,
                effects,
                villainous,
            } => self.chooses_one(player, effects, villainous),
            &ChoiceEffect::FlipUntilAllHeads { with, damage } => self.mana_clash(with, damage),
            &ChoiceEffect::DraftExiled { tapped } => {
                let tapped = if tapped { " tapped" } else { "" };
                format!(
                    "starting with you, each player chooses one of the exiled cards and puts it \
                     onto the battlefield{tapped} under their control. Repeat this process until \
                     all cards exiled this way have been chosen"
                )
            }
            ChoiceEffect::BidLife => bidding(),
            &ChoiceEffect::BidLifeBetween { bidders, opening } => {
                let bidders = self.player(bidders);
                format!(
                    "{bidders} bid life. you start the bidding with a bid of {opening}. in turn \
                     order, each player may top the high bid. the bidding ends if the high bid \
                     stands"
                )
            }
            &ChoiceEffect::Vote { options, then } => self.votes(options, then),
            &ChoiceEffect::ForEachVote { option, then } => self.for_each_vote(option, then),
            &ChoiceEffect::SecretVote { options, then } => self.secret_votes(options, then),
            &ChoiceEffect::JoinMana { then } => self.joined_mana(then),
            &ChoiceEffect::ModifyInChosenOrder { objects, then, .. } => {
                self.in_chosen_order(objects, then)
            }
            ChoiceEffect::RedistributeLifeTotals => redistributing(),
            &ChoiceEffect::CopyLandsOfChosenType { model } => format!(
                "choose a nonbasic land type. Each land you control of that type becomes a copy \
                 of {} until end of turn and gains haste until end of turn",
                self.objects(model)
            ),
            &ChoiceEffect::AlternateExileFromHand { player } => self.exiles_in_turns(player),
            ChoiceEffect::BalanceToFewest => {
                balanced("players sacrifice creatures and discard cards")
            }
            &ChoiceEffect::Counters(CounterChoice::PutOrRemoveCounter { on, kind }) => {
                let on = self.objects(on);
                let counter = with_article(&format!("{} counter", kind.name()));
                format!("put {counter} on {on} or remove one from it")
            }
            &ChoiceEffect::Counters(CounterChoice::AdjustEachCounterKind { on }) => {
                let on = self.objects(on);
                format!(
                    "for each kind of counter on {on}, put another counter of that kind on it \
                     or remove one from it"
                )
            }
            &ChoiceEffect::Counters(CounterChoice::PutUpTo {
                objects,
                kind,
                most,
            }) => self.counters_up_to_amount(objects, kind, *most),
            &ChoiceEffect::Counters(CounterChoice::RepeatPlacedCounters(on)) => {
                self.repeat_placed_counters(on)
            }
            // [`Ctx::measured_by_choice`] words it with what reads the mana value.
            &ChoiceEffect::ChooseForManaValue(among) => {
                let one = self.one_measured(among);
                format!("choose {one}")
            }
            &ChoiceEffect::Counters(CounterChoice::AddEachCounterKind { to }) => {
                let target = self.recipients(to);
                let pronoun = match to {
                    Recipients::Both(Players::Target(a), Objects::Target(b)) if a == b => {
                        "that permanent or player".to_owned()
                    }
                    Recipients::Players(Players::Target(_)) => "that player".to_owned(),
                    Recipients::Permanents(Objects::Target(_)) => "that permanent".to_owned(),
                    _ => target.clone(),
                };
                format!(
                    "for each kind of counter on {target}, give {pronoun} another counter of \
                     that kind"
                )
            }
            &ChoiceEffect::Counters(CounterChoice::MoveAnyNumber { from, to, kind }) => {
                let from = self.objects(from);
                let to = self.objects(to);
                let kind = kind.map_or_else(String::new, |kind| format!("{} ", kind.name()));
                format!("move any number of {kind}counters from {from} onto {to}")
            }
            ChoiceEffect::ChooseLandOrNonlandRevealUntil => {
                "choose land or nonland. Reveal cards from the top of your library until you \
                 reveal a card of the chosen kind. Put that card into your hand and the rest on \
                 the bottom of your library in a random order"
                    .to_owned()
            }
            ChoiceEffect::ChooseLandOrNonlandRevealUntilAnyOrder => {
                "choose land or nonland and reveal cards from the top of your library until you \
                 reveal a card of the chosen kind. Put that card into your hand and put all other \
                 cards revealed this way on the bottom of your library in any order"
                    .to_owned()
            }
            ChoiceEffect::RevealUntilCapped(capped) => self.reveal_until_capped(*capped),
            ChoiceEffect::RevealUntilMatches {
                count,
                filter,
                take,
                shuffle_rest,
            } => self.reveal_until_matches(**count, **filter, *take, *shuffle_rest),
            ChoiceEffect::GreatestExiledTakesExtraTurn => GREATEST_EXILED.to_owned(),
            ChoiceEffect::EachPlayerChoosesCreatureType { .. }
            | ChoiceEffect::EachPlayerChoosesCreatureTypeSparing { .. } => {
                "each player chooses a creature type".to_owned()
            }
            ChoiceEffect::EachPlayerSecretlyChoosesNumber => {
                "each player secretly chooses a number. Then those numbers are revealed. Each \
                 player with the highest number loses that much life"
                    .to_owned()
            }
            ChoiceEffect::EachPlayerRevealsSecretNumber => super::turns::revealing_numbers(),
            ChoiceEffect::SecretNumbers { players, max } => self.secret_numbers(*players, *max),
            ChoiceEffect::SecretNumbersKept { least, .. } => super::turns::hiding_items(*least),
            ChoiceEffect::SecretSelections { choosers, among } => {
                self.secret_selections(*choosers, *among)
            }
            ChoiceEffect::OpponentsBidForExiled { .. } => {
                self.this_named.set(true);
                let source = self.this_word();
                format!(
                    "each opponent secretly chooses a number 0 or greater. Then those numbers are \
                     revealed. Choose an opponent with the highest number. {source} deals that \
                     much damage to them, then they may cast a spell from among those cards \
                     without paying its mana cost. You put a card from among them that wasn't \
                     cast this way into your hand"
                )
            }
            ChoiceEffect::ChooseLandOrNonlandOpponentGuesses => {
                "choose land or nonland. An opponent guesses whether the top card of your \
                 library is the chosen kind. Reveal that card"
                    .to_owned()
            }
            ChoiceEffect::GuessAbove { player, over } => self.guess_above(*player, **over),
            ChoiceEffect::GuessUnused { first, last } => guesses::unused_number(*first, *last),
            ChoiceEffect::GuessChosenManaValue { player, over } => {
                let who = self.player(*player);
                let verb = if *player == Players::You {
                    "guess"
                } else {
                    "guesses"
                };
                format!("{who} {verb} whether the card's mana value is greater than {over}")
            }
        }
    }

    /// "For each player, destroy up to one nonbasic land that player controls."
    fn up_to_one_of_each(&mut self, players: Players, among: Filter, verb: &str) -> String {
        let who = if players == Players::EachOpponent {
            "opponent"
        } else {
            "player"
        };
        let permanent = self.noun(among, Kind::Permanent).singular(Kind::Permanent);
        format!("for each {who}, {verb} up to one {permanent} that player controls")
    }

    /// "Then destroy all Plains that weren't chosen this way by any player."
    fn unchosen_destroyed(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Choice(choice @ ChoiceEffect::ChooseAcrossPlayers { among, .. }),
            Effect::Destroy {
                objects: Objects::All { .. },
                ..
            },
        ] = effects
        else {
            return None;
        };
        let choosing = self.choice(choice);
        let all = self.noun(**among, Kind::Permanent).plural(Kind::Permanent);
        Some(vec![
            choosing,
            format!("then destroy all {all} that weren't chosen this way by any player"),
        ])
    }

    /// The choice of a permanent for each player and what is done to those chosen are one
    /// sentence, and so is a search each player whose permanent it was may make: "For each land
    /// destroyed this way, its controller may search their library for a basic land card, put it
    /// onto the battlefield tapped, then shuffle."
    pub(super) fn chosen_for_each_player(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        if let Some(clauses) = self.others_sacrificed(effects) {
            return Some(clauses);
        }
        if let Some(clauses) = self.one_chosen_destroyed_at_random(effects) {
            return Some(clauses);
        }
        if let Some(clauses) = self.copy_of_one_chosen(effects) {
            return Some(clauses);
        }
        if let Some(clauses) =
            (self.pile_sacrificed(effects)).or_else(|| self.only_piles_in_combat(effects))
        {
            return Some(clauses);
        }
        if let Some(clauses) = (self.each_controls_the_other(effects))
            .or_else(|| self.own_types_returned(effects))
            .or_else(|| self.opponents_chose_of_revealed(effects))
        {
            return Some(clauses);
        }
        if let Some(clauses) = self.chosen_types_returned(effects) {
            return Some(clauses);
        }
        if let Some(clauses) = self.unchosen_types_destroyed(effects) {
            return Some(clauses);
        }
        if let [
            Effect::Choice(choice @ ChoiceEffect::ChooseUntilUnpaid { .. }),
            Effect::ReturnToHand(Objects::Those),
        ] = effects
        {
            return Some(vec![
                self.choice(choice),
                "then put the last chosen card into your hand".to_owned(),
            ]);
        }
        if let Some(clauses) = self.unchosen_destroyed(effects) {
            return Some(clauses);
        }
        let [
            Effect::Choice(ChoiceEffect::ChooseForEachPlayer { players, among, .. }),
            act,
            rest @ ..,
        ] = effects
        else {
            return None;
        };
        #[allow(
            clippy::wildcard_enum_match_arm,
            reason = "no other act is worded with it"
        )]
        let (verb, done) = match act {
            Effect::Destroy {
                objects: Objects::Those,
                ..
            } => ("destroy", "destroyed"),
            Effect::Exile(Objects::Those) => ("exile", "exiled"),
            _ => return None,
        };
        let mut clauses = vec![self.up_to_one_of_each(*players, *among, verb)];
        match rest {
            [] => {}
            [
                Effect::ForEachPlayer {
                    players: Players::EachPlayer,
                    starting_with_you: false,
                    effect:
                        Effect::If {
                            condition:
                                Condition::Compare(
                                    Amount::ThoseOf(Players::ThatPlayer),
                                    Comparison::AtLeast,
                                    Amount::Fixed(1),
                                ),
                            then:
                                Effect::May {
                                    player: Players::ThatPlayer,
                                    effect:
                                        Effect::Search {
                                            player: Players::ThatPlayer,
                                            filter,
                                            count: Amount::Fixed(1),
                                            found: Found::OntoBattlefieldTapped,
                                        },
                                },
                            otherwise: None,
                        },
                },
            ] => {
                let lost = if is_land(*among) { "land" } else { "permanent" };
                let card = Kind::Card(None);
                let found = with_article(&self.noun(*filter, card).singular(card));
                clauses.push(format!(
                    "for each {lost} {done} this way, its controller may search their library for \
                     {found}, put it onto the battlefield tapped, then shuffle"
                ));
            }
            _ => return None,
        }
        Some(clauses)
    }
}

impl Ctx {
    /// "For each player, choose a creature that player controls. Each player sacrifices all creatures
    /// they control not chosen this way."
    fn others_sacrificed(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Choice(
                choice @ ChoiceEffect::ChooseOneForEachPlayer {
                    players: Players::EachPlayer,
                    among,
                    ..
                },
            ),
            Effect::Sacrifice(Objects::ExceptThose(Objects::All {
                zone: Zone::Battlefield,
                filter,
            })),
        ] = effects
        else {
            return None;
        };
        if filter != among {
            return None;
        }
        let permanents = self.noun(*among, Kind::Permanent).plural(Kind::Permanent);
        Some(vec![
            self.choice(choice),
            format!("each player sacrifices all {permanents} they control not chosen this way"),
        ])
    }
}

/// "Each player chooses a number of lands they control equal to ... Players [do the rest] the same
/// way."
pub(super) fn balanced(rest: &str) -> String {
    format!(
        "each player chooses a number of lands they control equal to the number of lands \
         controlled by the player who controls the fewest, then sacrifices the rest. {rest} the \
         same way"
    )
}
