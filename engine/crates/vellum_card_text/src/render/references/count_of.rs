//! A number of things: "a card", "two cards", "X cards", "a card for each creature you
//! control".

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::counted;
use crate::Zone;
use crate::effect::{Amount, Objects, PaidAmount, Players, Span, Tally};
use crate::filter::Filter;

impl Ctx {
    /// The cards of `filter` where all of them are meant: all of two kinds are "creature and
    /// land cards".
    pub(in crate::render) fn all_of_the_kinds(&mut self, filter: Filter, kind: Kind) -> String {
        let cards = self.noun(filter, kind).plural(kind);
        if matches!(filter, Filter::AnyOf(_)) {
            cards.replace(" or ", " and ")
        } else {
            cards
        }
    }

    /// "Opponent who controls fewer creatures than you": [`Self::players_with_more`] turned
    /// around. Life is not counted, so it is "less life than you".
    fn players_with_fewer(&mut self, players: Players, amount: Amount) -> String {
        let word = if matches!(amount, Amount::Life(_)) {
            " less "
        } else {
            " fewer "
        };
        let more = self.players_with_more(players, 1, amount).0;
        more.replacen(" more ", word, 1)
    }

    /// A number of things: "a card", "two cards", "X cards", "that many cards", "a card for
    /// each creature you control".
    pub(in crate::render) fn count_of(
        &mut self,
        amount: Amount,
        singular: &str,
        plural: &str,
    ) -> String {
        if self.says_x(amount) {
            return format!("X {plural}");
        }
        // "If it had one or more counters on it, you may put that number of +1/+1 counters".
        if self.is_counter_total_asked(amount) {
            return format!("that number of {plural}");
        }
        // The discarded card is "it" in the ability that its discard made.
        if amount == Amount::Carried && matches!(self.carried_as, Some(Amount::ManaValue(_))) {
            return format!("{plural} equal to its mana value");
        }
        // Bladecoil Serpent's "for each {U}{U} spent to cast it, draw a card".
        if let Some((times, group)) = super::super::words::spent_groups(amount) {
            return format!(
                "{} for each {group} spent to cast it",
                counted(times, singular, plural)
            );
        }
        if let Some((n, each)) = self.counters_beyond_the_first(amount) {
            let what = match n {
                1 => super::super::words::with_article(singular),
                _ => counted(n, singular, plural),
            };
            return format!("{what} for each {each}");
        }
        // "Draws a card for each charge counter on this artifact".
        if let Amount::Counters(on @ Objects::This, kind) = amount
            && singular == "card"
        {
            let each = self.for_each_counter(on, kind);
            return format!("{} {each}", super::super::words::with_article(singular));
        }
        // "Draw a card for each counter on it".
        if let Amount::AllCounters(on @ Objects::This) = amount
            && singular == "card"
        {
            let on = self.each_of(*on);
            let card = super::super::words::with_article(singular);
            return format!("{card} for each counter on {on}");
        }
        match amount {
            Amount::Fixed(n)
            | Amount::Divided {
                total: crate::DividedTotal::Fixed(n),
                ..
            }
            | Amount::DividedEvenly {
                total: crate::DividedTotal::Fixed(n),
                ..
            } => counted(n, singular, plural),
            Amount::X
            | Amount::TriggeringX
            | Amount::Divided {
                total:
                    crate::DividedTotal::X
                    | crate::DividedTotal::Carried
                    | crate::DividedTotal::Of(_)
                    | crate::DividedTotal::UpTo(_),
                ..
            }
            | Amount::DividedEvenly {
                total:
                    crate::DividedTotal::X
                    | crate::DividedTotal::Carried
                    | crate::DividedTotal::Of(_)
                    | crate::DividedTotal::UpTo(_),
                ..
            } => format!("X {plural}"),
            // "Draw cards equal to that result".
            Amount::ThatMany
                if let Some(result) = self.result
                    && plural == "cards" =>
            {
                format!("cards equal to {result}")
            }
            // "A number of Treasure tokens equal to the other result".
            Amount::ThatMany if let Some(result) = self.result => {
                format!("a number of {plural} equal to {result}")
            }
            // "A Faerie token for each spell and ability countered this way".
            Amount::ThatMany if self.done_this_way == Some("countered") => format!(
                "{} for each spell and ability countered this way",
                super::super::words::with_article(singular)
            ),
            // "A 1/1 white and blue Merfolk creature token for each permanent returned to its
            // owner's hand this way".
            Amount::ThatMany
                if singular.ends_with("token")
                    && let Some(kind) = self.returned_this_way.as_deref() =>
            {
                format!(
                    "{} for each {kind} returned to its owner's hand this way",
                    super::super::words::with_article(singular)
                )
            }
            // The trigger's amount, "that many": Light of Promise's "put that many +1/+1
            // counters on this creature" after "whenever you gain life".
            // After a payment of {X}, the number is X.
            Amount::ThatMany if self.paid_x => format!("X {plural}"),
            Amount::TwoToTheX => format!("2ˣ {plural}"),
            Amount::Times(n, Amount::X) => {
                let times = match n {
                    2 => "twice".to_owned(),
                    _ => format!("{} times", super::super::words::number(n)),
                };
                format!("{times} X {plural}")
            }
            Amount::ThatMany
            | Amount::Carried
            | Amount::DieResult
            | Amount::TriggeringTargets
            | Amount::ShuffledFor(_)
            | Amount::DiscardedThisWayBy(_) => {
                format!("that many {plural}")
            }
            // "A Rat token for each 1 life they paid this way" (Plague of Vermin).
            Amount::LifePaidThisWayBy(players) => {
                let who = if players == Players::ThatPlayer {
                    "they".to_owned()
                } else {
                    self.player(players)
                };
                let one = super::super::words::with_article(singular);
                format!("{one} for each 1 life {who} paid this way")
            }
            // "A number of Squirrel tokens equal to the amount of mana they paid this way" (Liege
            // of the Hollows).
            Amount::ManaPaidThisWayBy(players) => {
                let who = if players == Players::ThatPlayer {
                    "they".to_owned()
                } else {
                    self.player(players)
                };
                format!("a number of {plural} equal to the amount of mana {who} paid this way")
            }
            // "A Spirit token for each nontoken creature you controlled that was destroyed this way".
            Amount::DestroyedMatching(&filter) => {
                let one = super::super::words::with_article(singular);
                let (kind, whose) = self.kind_that_left(filter, false);
                format!("{one} for each {kind}{whose} destroyed this way")
            }
            Amount::SacrificedMatching(&filter) => {
                let one = super::super::words::with_article(singular);
                let (kind, whose) = self.kind_that_left(filter, false);
                format!("{one} for each {kind}{whose} sacrificed this way")
            }
            // "A card for each past vote".
            // "A card for each vote they received".
            Amount::VotesReceived => {
                let one = super::super::words::with_article(singular);
                format!("{one} for each vote they received")
            }
            Amount::Votes(option) => {
                let one = super::super::words::with_article(singular);
                format!("{one} for each {}", self.vote_for(option))
            }
            // "Two +1/+1 counters for each sprout vote".
            Amount::Times(n, &Amount::Votes(option)) => format!(
                "{} for each {}",
                counted(n, singular, plural),
                self.vote_for(option)
            ),
            Amount::Times(2, Amount::ThatMany) => format!("twice that many {plural}"),
            Amount::Paid(PaidAmount::CountersPaid) if self.names_number_removed() => {
                format!("that many {plural}")
            }
            Amount::Plus(n, Amount::ThatMany) => {
                format!("that many {plural} plus {}", super::super::words::number(n))
            }
            Amount::DestroyedThisWay => {
                let kind = self.destroyed_kind();
                format!(
                    "{} for each {kind} destroyed this way",
                    super::super::words::with_article(singular)
                )
            }
            Amount::CountersPutThisWay => format!(
                "{} for each counter put on a creature this way",
                super::super::words::with_article(singular)
            ),
            Amount::Times(n, Amount::DestroyedThisWay) => {
                let kind = self.destroyed_kind();
                format!(
                    "{} for each {kind} destroyed this way",
                    counted(n, singular, plural)
                )
            }
            Amount::ThoseOf(players) => {
                let who = match players {
                    Players::ThatPlayer => "they".to_owned(),
                    other @ (Players::You
                    | Players::EachOpponent
                    | Players::EachPlayer
                    | Players::Target(_)
                    | Players::YouAndTarget(_)
                    | Players::ControllerOf(_)
                    | Players::OpponentsOfController(_)
                    | Players::OwnerOf(_)
                    | Players::Enchanted
                    | Players::DefendingPlayer
                    | Players::ModeChooser
                    | Players::GiftRecipient
                    | Players::Chosen
                    | Players::MostLife
                    | Players::NotedInDraft(_)
                    | Players::LeastLife
                    | Players::EachTeammate
                    | Players::Who(..)
                    | Players::SubgameNonwinners
                    | Players::ClashOpponent
                    | Players::RightOfController
                    | Players::NextSeated(..)
                    | Players::OneOfChosen
                    | Players::OtherChosen
                    | Players::WhoChose(_)
                    | Players::ChosenForCost
                    | Players::YouAndChosen
                    | Players::YouAndThatPlayer
                    | Players::YouAndDefendingPlayer
                    | Players::YouAndAttacked
                    | Players::Unable
                    | Players::OpponentsUnable
                    | Players::SacrificedThisWay
                    | Players::AttackedThisTurn
                    | Players::ControllerWhenBlockedBy { .. }
                    | Players::LostLifeThisTurn
                    | Players::TargetOrController(_)
                    | Players::DamagedOpponents
                    | Players::VotingWithYou(_)
                    | Players::YouAnd(_)
                    | Players::DamagedThisWay
                    | Players::Unpaid
                    | Players::HighestRollers
                    | Players::WithNumber(_)
                    | Players::DidntDiscard(_)
                    | Players::DidntDiscardCount { .. }
                    | Players::DealtCombatDamageByThisThisTurn
                    | Players::AttackedByThisTurn(_)
                    | Players::OpponentsWhoAttackedYou
                    | Players::OpponentsWho(_)
                    | Players::OpponentsControllingMore(_)
                    | Players::ControllingMostPermanents
                    | Players::EachOther(_)) => {
                        if self.subject == Some(other) {
                            "they".to_owned()
                        } else {
                            self.player(other)
                        }
                    }
                };
                format!(
                    "{} for each of those permanents {who} controlled",
                    super::super::words::with_article(singular)
                )
            }
            // "Draw cards equal to the number of cards in your hand."
            Amount::Count(crate::effect::Objects::InZoneOf {
                zone: crate::Zone::Hand,
                filter: crate::Filter::Any,
                ..
            }) if singular == "card" => format!("{plural} equal to {}", self.amount(amount)),
            // Squad Commander's "create a ... token for each creature in your party".
            Amount::Party(Players::You) => format!(
                "{} for each creature in your party",
                super::super::words::with_article(singular)
            ),
            Amount::Paid(PaidAmount::ColorsSpent) => format!(
                "{} for each color of mana spent to cast {}",
                super::super::words::with_article(singular),
                self.this
            ),
            Amount::Paid(PaidAmount::ColorsSpentOf(objects)) => format!(
                "{} for each color of mana spent to cast {}",
                super::super::words::with_article(singular),
                self.objects(objects)
            ),
            // "Draw a card for each creature type noted for target permanent".
            Amount::NotedTypes(objects) => format!(
                "{} for each creature type noted for {}",
                super::super::words::with_article(singular),
                self.objects(objects)
            ),
            Amount::Paid(PaidAmount::ActivationColorsSpent) => format!(
                "{} for each color of mana spent to activate this ability",
                super::super::words::with_article(singular)
            ),
            Amount::Paid(PaidAmount::ActivationManaFrom(from)) => format!(
                "{} for each {}",
                super::super::words::with_article(singular),
                super::super::dice::mana_from(from)
            ),
            Amount::Distinct(crate::Quality::Color, objects) => format!(
                "{} for each color among {}",
                super::super::words::with_article(singular),
                self.counted_objects(*objects)
            ),
            Amount::Count(objects) => format!(
                "{} for each {}",
                super::super::words::with_article(singular),
                self.one_of_counted(*objects)
            ),
            // "Draw cards equal to twice the number of Auras you control."
            Amount::Times(_, Amount::Count(_)) if self.says_number_of() => {
                format!("{plural} equal to {}", self.amount(amount))
            }
            // "Create two 1/1 green Saproling creature tokens for each card of the chosen type
            // revealed this way."
            Amount::Times(n, Amount::Count(objects)) => format!(
                "{} for each {}",
                counted(n, singular, plural),
                self.one_of_counted(**objects)
            ),
            // "Draws that many cards minus one" (Dark Deal).
            Amount::Difference(Amount::DiscardedThisWayBy(_), &Amount::Fixed(fewer)) => format!(
                "that many {plural} minus {}",
                super::super::words::number(fewer)
            ),
            // "For each creature blocking it beyond the first".
            Amount::Difference(Amount::Count(objects), &Amount::Fixed(first)) => format!(
                "{} for each {} {}",
                super::super::words::with_article(singular),
                self.one_of_counted(**objects),
                super::super::block_keywords::beyond(first)
            ),
            Amount::PlayersAttacked => format!(
                "{} for each opponent you attacked with a creature this combat",
                super::super::words::with_article(singular),
            ),
            Amount::Paid(PaidAmount::CrewPaymentCount) => format!(
                "{} for each creature that crewed it",
                super::super::words::with_article(singular),
            ),
            // "Draw a card for each Aura you controlled that was attached to it."
            Amount::AttachedToRecipient(&filter) => {
                format!(
                    "{} attached to that creature",
                    self.attachment_noun(filter, false)
                )
            }
            Amount::WereAttached(&filter) => format!(
                "{} for each {} that was attached to it",
                super::super::words::with_article(singular),
                self.was_attached(filter, false)
            ),
            // Skullmulcher's "draw a card for each creature it devoured".
            Amount::Devoured(objects) => format!(
                "{} for each creature {} devoured",
                super::super::words::with_article(singular),
                self.objects(objects)
            ),
            // Bat Colony's "create a ... token for each mana from a Cave spent to cast it".
            Amount::Paid(PaidAmount::ManaSpentFrom { objects, from }) => format!(
                "{} for each mana from {} spent to cast {}",
                super::super::words::with_article(singular),
                super::super::words::with_article(from.name()),
                self.cast_object(objects)
            ),
            Amount::Paid(PaidAmount::ManaSpentFromType { objects, from }) => format!(
                "{} for each mana from {} spent to cast {}",
                super::super::words::with_article(singular),
                super::super::words::plural_types(from),
                self.cast_object(objects)
            ),
            Amount::Paid(PaidAmount::SnowManaSpent) => format!(
                "{} for each {{S}} spent to cast this spell",
                super::super::words::with_article(singular)
            ),
            Amount::Paid(PaidAmount::UpkeepManaSpent(colors)) => format!(
                "{} for each {} spent this way",
                super::super::words::with_article(singular),
                upkeep_color_symbols(colors)
            ),
            // "Draw a card for each card you've discarded this turn."
            Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn) => format!(
                "{} for each card you've discarded this turn",
                super::super::words::with_article(singular)
            ),
            // Captain Benjamin Sisko's "create a ... token for each dilemma you've faced this turn".
            Amount::Tally(Players::You, Tally::DilemmasFaced, Span::ThisTurn) => format!(
                "{} for each dilemma you've faced this turn",
                super::super::words::with_article(singular)
            ),
            // April O'Neil, Hacktivist's "draw a card for each card type among spells you've cast
            // this turn".
            Amount::Tally(Players::You, Tally::SpellCardTypes, Span::ThisTurn) => format!(
                "{} for each card type among spells you've cast this turn",
                super::super::words::with_article(singular)
            ),
            Amount::Tally(Players::You, Tally::SacrificedTypes, Span::ThisTurn) => format!(
                "{} for each card type among permanents you've sacrificed this turn",
                super::super::words::with_article(singular)
            ),
            // Iridescent Hornbeetle's "create a ... token for each +1/+1 counter you've put on
            // creatures under your control this turn".
            Amount::Tally(Players::You, Tally::PlusOnePlacedOnOwnCreatures, Span::ThisTurn) => {
                format!(
                    "{} for each +1/+1 counter you've put on creatures under your control this turn",
                    super::super::words::with_article(singular)
                )
            }
            // Rite of Ascension's "for each opponent you attacked this turn, create a ... token".
            Amount::Tally(Players::You, Tally::OpponentsAttacked, Span::ThisTurn) => format!(
                "{} for each opponent you attacked this turn",
                super::super::words::with_article(singular)
            ),
            // Season of Loss's "Draw a card for each creature that died under your control this
            // turn."
            Amount::Tally(Players::You, Tally::CreaturesDied, Span::ThisTurn) => format!(
                "{} for each creature that died under your control this turn",
                super::super::words::with_article(singular)
            ),
            // Excess's "create a Treasure token for each creature you controlled that dealt combat
            // damage to a player this turn."
            Amount::Tally(Players::You, Tally::CombatSourcesToPlayers, Span::ThisTurn) => format!(
                "{} for each creature you controlled that dealt combat damage to a player this turn",
                super::super::words::with_article(singular)
            ),
            // Kutzil's Flanker's "put a +1/+1 counter on this creature for each creature that left
            // the battlefield under your control this turn".
            Amount::Tally(Players::You, Tally::CreaturesLeft, Span::ThisTurn) => format!(
                "{} for each creature that left the battlefield under your control this turn",
                super::super::words::with_article(singular)
            ),
            // Caller of the Claw's "create a ... token for each nontoken creature put into your
            // graveyard from the battlefield this turn".
            Amount::Tally(players, Tally::ZoneMoves(moves), Span::ThisTurn) => format!(
                "{} for each {}",
                super::super::words::with_article(singular),
                self.moved_one(players, moves, "this turn")
            ),
            // "Create a number of Food tokens equal to the number of opponents you have",
            // "draw cards equal to ...".
            Amount::PlayersWho(Players::EachOpponent, crate::Condition::All([])) => {
                let lead = if singular == "card" {
                    ""
                } else {
                    "a number of "
                };
                format!("{lead}{plural} equal to the number of opponents you have")
            }
            // "For each creature that died this turn", whoever controlled it.
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn) => format!(
                "{} for each creature that died this turn",
                super::super::words::with_article(singular)
            ),
            Amount::PlayerCounters(Players::You, kind) => format!(
                "{} for each {} counter you have",
                super::super::words::with_article(singular),
                kind.name()
            ),
            Amount::PlayersWithMore(players, amount) => format!(
                "{} for each {}",
                super::super::words::with_article(singular),
                self.players_with_more(players, 1, *amount).0
            ),
            Amount::PlayersWithAtLeastMore(players, by, amount) => format!(
                "{} for each {}",
                super::super::words::with_article(singular),
                self.players_with_more(players, by, *amount).0
            ),
            // "Draw a card for each graveyard with seven or more cards in it": each player has
            // one graveyard, so Oracle text counts the graveyards.
            Amount::PlayersWho(
                Players::EachPlayer,
                &crate::Condition::Compare(
                    Amount::Count(&Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        players: Players::You,
                        filter: Filter::Any,
                    }),
                    crate::Comparison::AtLeast,
                    Amount::Fixed(least),
                ),
            ) => format!(
                "{} for each graveyard with {} or more cards in it",
                super::super::words::with_article(singular),
                super::super::words::number(least)
            ),
            Amount::PlayersWho(players, condition) => format!(
                "{} for each {}",
                super::super::words::with_article(singular),
                self.players_who(players, *condition).0
            ),
            Amount::Times(n, &Amount::PlayersWho(players, condition)) => format!(
                "{} for each {}",
                counted(n, singular, plural),
                self.players_who(players, *condition).0
            ),
            // Luxurious Locomotive's "create a Treasure token for each creature that crewed it this
            // turn".
            Amount::Paid(PaidAmount::CrewersThisTurn) => format!(
                "{} for each creature that crewed it this turn",
                super::super::words::with_article(singular)
            ),
            Amount::TimesRegeneratedThisTurn(_) => format!(
                "{} for each time it regenerated this turn",
                super::super::words::with_article(singular)
            ),
            Amount::Paid(PaidAmount::TimesKicked) => format!(
                "{} for each time it was kicked",
                super::super::words::with_article(singular)
            ),
            // "Draws X cards plus an additional card for each time they've cast a commander from the
            // command zone this game".
            Amount::Sum(&Amount::X, &Amount::CommanderCasts(players)) => {
                let who = self.has_cast_commander(players);
                format!("X {plural} plus an additional {singular} for each time {who}")
            }
            // Gluttonous Hellkite's "two +1/+1 counters on it for each creature sacrificed this way".
            Amount::Paid(PaidAmount::SacrificedForSpell) => format!(
                "{} for each creature sacrificed this way",
                super::super::words::with_article(singular)
            ),
            Amount::Times(n, &Amount::Paid(PaidAmount::SacrificedForSpell)) => format!(
                "{} for each creature sacrificed this way",
                counted(n, singular, plural)
            ),
            // "Mill three cards for each time it was kicked".
            Amount::Times(n, &Amount::Paid(PaidAmount::TimesKicked)) => format!(
                "{} for each time it was kicked",
                counted(n, singular, plural)
            ),
            // Lunar Insight's "draw a card for each different mana value among nonland
            // permanents you control".
            Amount::Distinct(crate::Quality::ManaValue, objects) => format!(
                "{} for each different mana value among {}",
                super::super::words::with_article(singular),
                self.counted_objects(*objects)
            ),
            // Blitzball Stadium's "draw a card for each kind of counter on it".
            Amount::Distinct(crate::Quality::CounterKind, on @ Objects::This) => format!(
                "{} for each kind of counter on {}",
                super::super::words::with_article(singular),
                self.naming(*on, "it".to_owned())
            ),
            // Fungal Sprouting's "create X 1/1 green Saproling creature tokens, where X is the
            // greatest power among creatures you control".
            // "Draw cards equal to the greatest mana value among permanents you control".
            other @ (Amount::Greatest(..)
            | Amount::ManaValueDestroyed
            | Amount::Least(..)
            | Amount::DamageTakenFromThisTurn { .. }
            | Amount::DamageTakenThisTurnFrom(..))
                if singular == "card" =>
            {
                format!("{plural} equal to {}", self.amount(other))
            }
            other @ (Amount::Greatest(..)
            | Amount::ManaValueDestroyed
            | Amount::Least(..)
            | Amount::DevouredMatching(..)
            | Amount::Distinct(..)
            | Amount::ExcessDamage(_)
            | Amount::DamageTakenThisTurn(_)
            | Amount::DamageTakenFromThisTurn { .. }
            | Amount::DamageTakenThisTurnFrom(..)
            | Amount::DamageBySourceThisTurn(_)
            | Amount::AttacksThisTurn(_)
            | Amount::GreatestExiledThisTurn(_)
            | Amount::LargestStoredResultGroup(_)
            | Amount::TimesMutated(_)
            | Amount::CastsOfCommander(_)
            | Amount::DamageDealtByThisToPlayerThisTurn(_)
            | Amount::AsCast(_)
            | Amount::NotedOnSpell(_)
            | Amount::WerePermanents(_)
            | Amount::BushidoPoints(_)
            | Amount::UnspentMana(_)
            | Amount::UnspentManaOf(..)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::AbilitiesAmong(..)
            | Amount::MatchingManaValues(_)
            | Amount::AllPlayerCounters(_)
            | Amount::UnlockedDoors(_)) => {
                format!("X {plural}, where X is {}", self.amount(other))
            }
            // "Draw a card for each opponent who controls fewer creatures than you": those of the
            // players who don't have as many or more.
            Amount::Difference(
                &Amount::PlayerCount(all),
                &Amount::PlayersWithAtLeastMore(players, 0, amount),
            ) if all == players => {
                let fewer = self.players_with_fewer(players, *amount);
                format!(
                    "{} for each {fewer}",
                    super::super::words::with_article(singular)
                )
            }
            // "Draw two cards for each opponent who controls fewer creatures than you".
            Amount::Times(
                n,
                &Amount::Difference(
                    &Amount::PlayerCount(all),
                    &Amount::PlayersWithAtLeastMore(players, 0, amount),
                ),
            ) if all == players => {
                let fewer = self.players_with_fewer(players, *amount);
                format!("{} for each {fewer}", counted(n, singular, plural))
            }
            // "Create a token for each opponent you have", unless the card counts them.
            Amount::PlayerCount(Players::EachOpponent) if !self.says_number_of() => format!(
                "{} for each opponent you have",
                super::super::words::with_article(singular)
            ),
            // "Draw cards equal to the difference".
            Amount::Difference(..) | Amount::AbsoluteDifference(..) => {
                format!("{plural} equal to {}", self.amount(amount))
            }
            // "Whenever you cast a spell with one or more blue mana symbols in its mana cost,
            // create that many tokens".
            Amount::ManaSymbols {
                objects: Objects::TriggeredOn,
                colors,
            } if self.triggered_on_symbols_of(colors) => format!("that many {plural}"),
            // "Create a Goat token for each white mana symbol in the mana costs of permanents you
            // control".
            Amount::ManaSymbols { objects, colors } => format!(
                "{} for each {}",
                super::super::words::with_article(singular),
                self.one_mana_symbol(objects, colors)
            ),
            // "+1/+1 for each of its colors".
            Amount::Times(n, Amount::ColorsOf(objects)) => format!(
                "{} for each of {} colors",
                counted(n, singular, plural),
                self.objects_possessive(*objects)
            ),
            Amount::Half {
                of: Amount::X,
                round_up,
            } => {
                let direction = if round_up { "up" } else { "down" };
                format!(
                    "half {} {plural}, rounded {direction}",
                    self.amount(Amount::X)
                )
            }
            other @ (Amount::Times(..)
            | Amount::DividedBy { .. }
            | Amount::Half { .. }
            | Amount::Fraction { .. }
            | Amount::Plus(..)
            | Amount::Sum(..)
            | Amount::Quotient(..)
            | Amount::Party(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::Paid(
                PaidAmount::EmergeToughness
                | PaidAmount::LifePaidToActivate(_)
                | PaidAmount::EntryLifePaid(_)
                | PaidAmount::TimesReplicated
                | PaidAmount::CountersPaid
                | PaidAmount::TotalPowerPaid
                | PaidAmount::ManaSpentOnEntrants
                | PaidAmount::ColorSpentOnX(_)
                | PaidAmount::ColorSpent(..)
                | PaidAmount::TimesKickedOf(_)
                | PaidAmount::TimesPaid(_)
                | PaidAmount::ManaSpent(_),
            )
            | Amount::ManaValue(_)
            | Amount::TotalToxic(_)
            | Amount::StickerTotal { .. }
            | Amount::ColorsOf(_)
            | Amount::ChosenColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::NameStickers { .. }
            | Amount::TypeWordCount(_)
            | Amount::GenericInCost(_)
            | Amount::AtMost(..)
            | Amount::Counters(..)
            | Amount::AllCounters(_)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::PlayerCounters(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::Devotion { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::CompletedDungeonsDistinct(_)
            | Amount::PlayerCount(_)
            | Amount::PlayersLost
            | Amount::RemovedFromDraft(_)
            | Amount::HighestNotedInDraft(_)
            | Amount::NotedLifeTotal(_)
            | Amount::StartingLife(_)
            | Amount::LifeAsTurnBegan(_)
            | Amount::UntappedLandsAsTurnBegan(_)
            | Amount::LandsPlayedThisTurn(_)
            | Amount::CommanderCasts(_)
            | Amount::GreatestCommanderManaValue(_)
            | Amount::IdentityColors(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::InstantsAndSorceriesCastBefore
            | Amount::GreatestDamageThisTurn
            | Amount::ModesChosen
            | Amount::PermanentAndSpellColorsThisTurn
            | Amount::ChosenNumber
            | Amount::KeptOnTop
            | Amount::DistinctDieResults
            | Amount::ChosenBefore
            | Amount::NontokensExiledThisWay
            | Amount::GreatestMovedManaValue
            | Amount::PowerExiledMatching(_)) => {
                // "Draw cards equal to its power", "mills cards equal to ...'s toughness",
                // but "draw a number of cards equal to the number of ...".
                let of_one_object = matches!(
                    other,
                    Amount::Power(_) | Amount::Toughness(_) | Amount::ManaValue(_)
                );
                let lead = if singular == "card" && of_one_object {
                    ""
                } else {
                    "a number of "
                };
                format!("{lead}{plural} equal to {}", self.amount(other))
            }
        }
    }
}

/// Formats `colors` as mana symbols joined by `" or "`, e.g. `"{B} or {R}"`.
pub(in crate::render) fn upkeep_color_symbols(colors: crate::Colors) -> String {
    let mut parts = Vec::new();
    for (color, sym) in [
        (crate::Colors::WHITE, "{W}"),
        (crate::Colors::BLUE, "{U}"),
        (crate::Colors::BLACK, "{B}"),
        (crate::Colors::RED, "{R}"),
        (crate::Colors::GREEN, "{G}"),
    ] {
        if colors.contains(color) {
            parts.push(sym);
        }
    }
    match parts.as_slice() {
        [] => "mana".to_owned(),
        [one] => (*one).to_owned(),
        [a, b] => format!("{a} or {b}"),
        [head @ .., last] => format!("{}, or {last}", head.join(", ")),
    }
}
