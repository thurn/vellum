//! Templates for the choices of [`ChoiceEffect`]: one made in secret, and one permanent for each
//! player with what happens to them, a token to create, or a counter put or removed.

mod put_tapped;

use super::Ctx;
use super::choice_piles::is_land;
use super::filters::Kind;
use super::guesses;
use super::reveal_capped::GREATEST_EXILED;
use super::turns::{bidding, redistributing};
use super::words::{list, types, with_article};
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
    /// "You may remove any number of +1/+1 counters from among creatures you control".
    fn counters_from_among(&mut self, among: Objects, kind: CounterKind) -> String {
        let among = self.several(among, false);
        self.plural = false;
        let kind = kind.name();
        format!("you may remove any number of {kind} counters from among {among}")
    }

    /// "Choose a counter on target permanent or player. Give that permanent or player another
    /// counter of that kind".
    fn duplicate_counter_kind(&mut self, to: Recipients) -> String {
        match to {
            Recipients::Both(Players::Target(player_spec), Objects::Target(obj_spec))
                if player_spec == obj_spec =>
            {
                let target = self.objects(Objects::Target(obj_spec));
                let kind = if target == "target permanent or player" {
                    "permanent or player"
                } else {
                    target.strip_prefix("target ").unwrap_or(target.as_str())
                };
                format!(
                    "choose a counter on {target}. Give that {kind} another counter of that kind"
                )
            }
            Recipients::Permanents(objects) => {
                let who = self.objects(objects);
                format!("choose a counter on {who}. Give it another counter of that kind")
            }
            Recipients::Players(players) => {
                let who = self.player(players);
                format!("choose a counter on {who}. Give that player another counter of that kind")
            }
            _ => "choose a counter on that permanent or player. Give that permanent or player another counter of that kind".to_owned(),
        }
    }

    /// "Choose a counter on target permanent or suspended card. Remove that counter from that
    /// permanent or card or put another of those counters on it."
    fn add_or_remove_counter_kind(&mut self, to: Recipients) -> String {
        match to {
            Recipients::Permanents(objects) => {
                let target = self.objects(objects);
                let noun = if target == "target permanent or suspended card" {
                    "permanent or card"
                } else {
                    target.strip_prefix("target ").unwrap_or(target.as_str())
                };
                format!(
                    "choose a counter on {target}. Remove that counter from that {noun} or put \
                     another of those counters on it"
                )
            }
            _ => "choose a counter on that permanent or card. Remove that counter from that \
                  permanent or card or put another of those counters on it"
                .to_owned(),
        }
    }

    /// "For each flip you won, create a token that's a copy of that creature."
    pub(super) fn copy_for_each_flip(
        &mut self,
        player: Players,
        of: Objects,
        except: Option<ExceptIx>,
        arrival: Arrival,
    ) -> Vec<String> {
        let (named, one) = (Some("that creature"), Amount::Fixed(1));
        let copy = self.copies_created(player, of, named, one, except, arrival);
        self.plural = true;
        vec![format!("for each flip you won, {copy}")]
    }

    /// "For each player, you choose from among the permanents that player controls an artifact
    /// and a creature. Then each player sacrifices all other nonland permanents they control."
    fn choose_by_type(
        &mut self,
        players: Players,
        choose_from: Filter,
        among: Filter,
        categories: &[Types],
    ) -> String {
        let choices = categories
            .iter()
            .map(|&category| with_article(&list(&types(category), "or")))
            .collect::<Vec<_>>();
        let choices = list(&choices, "and");
        let kind = Kind::Permanent;
        let from = self.noun(choose_from, kind).plural(kind);
        let pool = self.noun(among, kind).plural(kind);
        let each = match players {
            Players::EachOpponent => "each opponent",
            _ => "each player",
        };
        format!(
            "for {each}, you choose from among the {from} that player controls {choices}. Then \
             {each} sacrifices all other {pool} they control"
        )
    }

    /// "Each opponent chooses two cards in their graveyard and exiles the rest"
    /// ([`ChoiceEffect::KeepInGraveyardExileRest`]).
    fn keeps(&mut self, players: Players, keep: u8) -> String {
        let who = self.player(players);
        let cards = self.count_of(Amount::Fixed(keep), "card", "cards");
        format!("{who} chooses {cards} in their graveyard and exiles the rest")
    }

    /// "Exile a permanent you control or a card from your hand or graveyard"
    /// ([`ChoiceEffect::ExileOneOfOwn`]).
    fn exiles_own(&mut self, player: Players, zones: ZoneSet) -> String {
        let who = self.player(player);
        let (verb, control, whose) = if player == Players::You {
            ("exile".to_owned(), "you control", "your")
        } else {
            (format!("{who} exiles"), "they control", "their")
        };
        let mut what = Vec::new();
        if zones.contains(Zone::Battlefield) {
            what.push(format!("a permanent {control}"));
        }
        let cards: Vec<String> = [(Zone::Hand, "hand"), (Zone::Graveyard, "graveyard")]
            .into_iter()
            .filter(|&(zone, _)| zones.contains(zone))
            .map(|(_, name)| name.to_owned())
            .collect();
        if !cards.is_empty() {
            what.push(format!("a card from {whose} {}", list(&cards, "or")));
        }
        format!("{verb} {}", list(&what, "or"))
    }

    /// "For each permanent destroyed this way, its controller reveals cards ..."
    /// ([`ChoiceEffect::RevealForDestroyed`]).
    fn reveals_for_destroyed(&mut self, matching: Filter) -> String {
        let kind = Kind::Card(None);
        let card = with_article(&self.noun(matching, kind).singular(kind));
        format!(
            "for each permanent destroyed this way, its controller reveals cards from the top of \
             their library until {card} is revealed and exiles that card. Those players put the \
             exiled cards onto the battlefield, then shuffle"
        )
    }

    /// "Each opponent sacrifices an artifact creature and a nonartifact creature of their
    /// choice" ([`ChoiceEffect::SacrificeByFilters`]).
    fn sacrifices_by_filters(&mut self, players: Players, filters: &[Filter]) -> String {
        self.sacrificers = Some(players);
        let verb = ("sacrifice", "sacrifices");
        self.clause(players, verb, |c| {
            let kind = Kind::Permanent;
            let each: Vec<String> = filters
                .iter()
                .map(|&filter| c.noun(filter, kind).indefinite(kind))
                .collect();
            let whose = if players == Players::You {
                "your"
            } else {
                "their"
            };
            format!("{} of {whose} choice", list(&each, "and"))
        })
    }

    /// "Then secretly choose Human, Merfolk, or Goblin", or "for each player, choose up to one
    /// nonbasic land that player controls", or "create your choice of a Blood token, a Clue token,
    /// or a Food token".
    #[allow(clippy::too_many_lines, reason = "one arm per choice")]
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
            | ChoiceEffect::Counters(
                CounterChoice::PutChosenCounterKind { .. }
                | CounterChoice::MoveChosenCounters { .. }
                | CounterChoice::SpreadChosenKind { .. }
                | CounterChoice::SubstituteEachKind { .. },
            )) => {
                self.later_choice(c)
            }
            ChoiceEffect::Joint(joint) => self.joint(joint),
            c @ (ChoiceEffect::KeepAmountSacrificeRest { .. }
            | ChoiceEffect::KeepInHandDiscardRest { .. }
            | ChoiceEffect::ExchangeChosenControl { .. }
            | ChoiceEffect::CreateCopiesForControllers { .. }
            | ChoiceEffect::CreateCopyOfOne { .. }
            | ChoiceEffect::ExilePiles { .. }
            | ChoiceEffect::MayCopyCardThatLeft { .. }
            | ChoiceEffect::ExileThroughValue { .. }
            | ChoiceEffect::CastWithinOrHand { .. }
            | ChoiceEffect::CastCounteredInExile
            | ChoiceEffect::DistinctByOpponents(_)
            | ChoiceEffect::EachChoosesOwn { .. }
            | ChoiceEffect::EachMayChoosePermanent(_)
            | ChoiceEffect::ExilePair(..)
            | ChoiceEffect::PhaseOutUnchosen { .. }
            | ChoiceEffect::DiscardOrSacrifice { .. }
            | ChoiceEffect::PayItsManaCostOrSacrifice { .. }
            | ChoiceEffect::SacrificeFromHitThenReveal
            | ChoiceEffect::KeepSharingWithChosen) => self.kept_or_copied(c),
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
            &ChoiceEffect::RotateNonlands(left) => {
                self.rotated_nonlands(if left { "to the left" } else { "to the right" })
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
            &ChoiceEffect::Vote { options, then } => self.votes(options, then),
            &ChoiceEffect::ForEachVote { option, then } => self.for_each_vote(option, then),
            &ChoiceEffect::SecretVote { options, then } => self.secret_votes(options, then),
            &ChoiceEffect::JoinMana { then } => self.joined_mana(then),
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
