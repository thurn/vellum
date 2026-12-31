//! The words of a replacement of milling, gaining life, flipping coins and entering untapped, of
//! one that adds a token to all or some kinds, and of one that changes where an object goes.

use super::super::Ctx;
use super::super::filters::{Kind, zone_name};
use super::super::words::types as type_names;
use super::super::words::{capitalized, list, number, with_article};
use crate::continuous::{DamageMatch, Duration, Replaced, Rewrite};
use crate::definition::CardDef;
use crate::effect::{Amount, DieAdjustmentPayment, Objects, Players, Recipients};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// "If a permanent with a wind counter on it would untap during its controller's untap step,
    /// remove all wind counters from it instead"
    /// ([`crate::Replacement::loses_counters_instead_of_untapping`]).
    pub(super) fn loses_counters_instead_of_untapping(
        &mut self,
        permanents: Filter,
        counters: crate::CounterKind,
    ) -> String {
        let kind = Kind::Permanent;
        let which = self.noun(permanents, kind).indefinite(kind);
        format!(
            "if {which} would untap during its controller's untap step, remove all {} counters \
             from it instead",
            counters.name()
        )
    }

    /// "If an opponent would mill one or more cards, they mill that many cards plus four
    /// instead", "if you would gain life, you gain twice that much life instead", "if an opponent
    /// would
    /// lose life, they lose twice that much life instead", "if one or
    /// more tokens would be created under your control, those tokens plus a 1/1 green Frog
    /// creature token are created instead", "lands you control enter untapped" and "the first
    /// time you flip one or more coins each turn, those coins come up heads and you win those
    /// flips".
    pub(super) fn replaced_happening(&mut self, replaces: Replaced, rewrite: Rewrite) -> String {
        match (replaces, rewrite) {
            (Replaced::Mill(players), Rewrite::Plus(n)) => {
                let (who, they) = self.who_would(players);
                format!(
                    "if {who} would mill one or more cards, {they} mill that many cards plus {} \
                     instead",
                    number(n)
                )
            }
            (Replaced::Mill(players), Rewrite::Multiply(n)) => {
                let (who, they) = self.who_would(players);
                let times = times(n);
                format!(
                    "if {who} would mill one or more cards, {they} mill {times} that many cards \
                     instead"
                )
            }
            (Replaced::GainLife(players), Rewrite::Multiply(n)) => {
                let (who, they) = self.who_would(players);
                let times = times(n);
                format!("if {who} would gain life, {they} gain {times} that much life instead")
            }
            (Replaced::GainLife(players), Rewrite::Plus(n)) => {
                let (who, they) = self.who_would(players);
                format!("if {who} would gain life, {they} gain that much life plus {n} instead")
            }
            (Replaced::GainLife(players), Rewrite::LoseThatMuchLife) => {
                let (who, they) = self.who_would(players);
                let (player, loses) = if they == "you" {
                    ("you", "lose")
                } else {
                    ("that player", "loses")
                };
                format!("if {who} would gain life, {player} {loses} that much life instead")
            }
            (Replaced::GainLifeByOwnSpellOrAbility, Rewrite::LoseThatMuchLife) => {
                "if a spell or ability would cause its controller to gain life, that player loses \
                 that much life instead"
                    .to_owned()
            }
            (Replaced::GainLife(players), Rewrite::GainNoLife) => {
                let (who, they) = self.who_would(players);
                let gains = if they == "you" {
                    "you gain"
                } else {
                    "that player gains"
                };
                format!("if {who} would gain life, {gains} no life instead")
            }
            (Replaced::GainLife(players), Rewrite::DrawInstead) => {
                let (who, they) = self.who_would(players);
                let draw = if they == "you" { "" } else { "they " };
                format!("if {who} would gain life, {draw}draw that many cards instead")
            }
            (Replaced::Scry(players), Rewrite::DrawInstead) => {
                let (who, they) = self.who_would(players);
                let draw = if they == "you" { "" } else { "they " };
                format!("if {who} would scry a number of cards, {draw}draw that many cards instead")
            }
            (Replaced::LoseLife(players), Rewrite::Multiply(n)) => {
                let (who, they) = self.who_would(players);
                let times = times(n);
                format!("if {who} would lose life, {they} lose {times} that much life instead")
            }
            (Replaced::RadiationLoss, Rewrite::GainThatMuchLife) => {
                "you gain life rather than lose life from radiation".to_owned()
            }
            (Replaced::Proliferate(players), Rewrite::Multiply(n)) => {
                let (who, they) = self.who_would(players);
                let they = if they == "you" { "" } else { "they " };
                let times = times(n);
                format!("if {who} would proliferate, {they}proliferate {times} instead")
            }
            (Replaced::SearchLibrary(players), Rewrite::SearchTop(n)) => {
                let (who, they) = self.who_would(players);
                let searches = if they == "you" {
                    "you search"
                } else {
                    "that player searches"
                };
                format!(
                    "if {who} would search a library, {searches} the top {} cards of that library \
                     instead",
                    number(n)
                )
            }
            (Replaced::CounteredByYou, Rewrite::ExileAndMayPlayFree) => {
                "if a spell or ability you control would counter a spell, instead exile that spell \
                 and you may play that card without paying its mana cost"
                    .to_owned()
            }
            (Replaced::DiscardedByOpponent, Rewrite::ToZoneWithCounters(_, kind, n)) => {
                let counters = super::super::arrival::render_counters(kind, n);
                format!(
                    "if a spell or ability an opponent controls causes you to discard {}, put it \
                     onto the battlefield with {counters} on it instead of putting it into your \
                     graveyard",
                    self.this
                )
            }
            (Replaced::ControllerDiscardsByOpponent, Rewrite::MayRevealToLibraryTop) => {
                "if a spell or ability an opponent controls causes you to discard a card, you may \
                 reveal that card and put it on top of your library instead of putting it \
                 anywhere else"
                    .to_owned()
            }
            (Replaced::VillainousChoice(players), Rewrite::AdditionalVillainousChoice) => {
                let (who, they) = self.who_would(players);
                format!(
                    "if {who} would face a villainous choice, {they} face that choice an \
                     additional time"
                )
            }
            (Replaced::CopySpell(players), Rewrite::ExtraSpellCopy) => {
                let (who, they) = self.who_would(players);
                let they = capitalized(they);
                format!(
                    "if {who} would copy a spell one or more times, instead copy it that many \
                     times plus an additional time. {they} may choose new targets for the \
                     additional copy"
                )
            }
            (Replaced::RollDie(players), Rewrite::ExtraDieIgnoreLowest) => {
                let (who, _) = self.who_would(players);
                format!(
                    "if {who} would roll one or more dice, instead roll that many dice plus one \
                     and ignore the lowest roll"
                )
            }
            (
                Replaced::RollDie(_),
                Rewrite::AdjustDie {
                    payment,
                    once_each_turn,
                },
            ) => {
                let pay = match payment {
                    DieAdjustmentPayment::Life(n) => format!("pay {n} life"),
                    DieAdjustmentPayment::RemoveCounter(kind) => {
                        format!("remove a {} counter from {}", kind.name(), self.this_word())
                    }
                };
                let once = if once_each_turn {
                    ". Do this only once each turn"
                } else {
                    ""
                };
                format!(
                    "after you roll a die, you may {pay}. If you do, increase or decrease the \
                     result by 1{once}"
                )
            }
            (Replaced::RollDie(_), Rewrite::PaidRerollOnce(n)) => {
                format!("once each turn, you may pay {{{n}}} to reroll one or more dice you rolled")
            }
            (Replaced::RollDie(players), Rewrite::ExchangeDieWithBasePt { sides }) => {
                let (who, _) = self.who_would(players);
                format!(
                    "if {who} would roll one or more d{sides}, instead roll them and you may \
                     exchange one result with {}'s base power or base toughness",
                    self.this_word()
                )
            }
            (Replaced::RollDie(players), Rewrite::ExtraPlanarDie) => {
                let (who, _) = self.who_would(players);
                format!(
                    "if {who} would roll one or more planar dice, instead roll that many planar \
                     dice plus one and ignore one"
                )
            }
            (Replaced::Tokens { players, .. }, Rewrite::PlusToken(token)) => {
                let under = if players == Players::You {
                    "your".to_owned()
                } else {
                    format!("{}'s", self.would_draw(players))
                };
                let token = self.tokens(token.0, Amount::Fixed(1));
                format!(
                    "if one or more tokens would be created under {under} control, those tokens \
                     plus {token} are created instead"
                )
            }
            (
                Replaced::Tokens {
                    players,
                    of: Some(types),
                    ..
                },
                Rewrite::Multiply(n),
            ) => {
                let under = if players == Players::You {
                    "your".to_owned()
                } else {
                    format!("{}'s", self.would_draw(players))
                };
                let kind = Kind::Permanent;
                let creature = self.noun(Filter::Types(types), kind).singular(kind);
                let times = times(n);
                format!(
                    "if one or more {creature} tokens would be created under {under} control, {times} that \
                     many of those tokens are created instead"
                )
            }
            (Replaced::Tokens { players, .. }, Rewrite::PlusTokenTo(types, token)) => {
                self.token_beside(players, &list(&type_names(types), "or"), token.0)
            }
            (Replaced::TokensOfSubtype { players, subtype }, Rewrite::PlusToken(token)) => {
                self.token_beside(players, subtype.name(), token.0)
            }
            (_, Rewrite::MayCreateInstead(tokens)) => self.tokens_instead(tokens),
            (_, Rewrite::FirstTokensAsChosenCopies(among)) => {
                let kind = Kind::Permanent;
                let noun = self.noun(*among, kind);
                let (chosen, copied) = (noun.indefinite(kind), noun.singular(kind));
                format!(
                    "the first time you would create one or more tokens during each of your \
                     turns, you may instead choose {chosen} other than {} and create that many \
                     tokens that are copies of that {copied}",
                    self.this
                )
            }
            (
                Replaced::Tokens {
                    players,
                    of: Some(types),
                    ..
                },
                Rewrite::CreateInstead(token),
            ) => {
                let under = if players == Players::You {
                    "your".to_owned()
                } else {
                    format!("{}'s", self.would_draw(players))
                };
                let kind = Kind::Permanent;
                let noun = self.noun(Filter::Types(types), kind).singular(kind);
                let tokens = self.tokens(token.0, Amount::ThatMany);
                format!(
                    "if one or more {noun} tokens would be created under {under} control, \
                     {tokens} are created instead"
                )
            }
            (Replaced::Scry(players), Rewrite::Plus(n)) => {
                let (who, they) = self.who_would(players);
                let they = if they == "you" { "" } else { "they " };
                format!(
                    "if {who} would scry a number of cards, {they}scry that many cards plus {} \
                     instead",
                    number(n)
                )
            }
            (Replaced::Surveil(players), Rewrite::Plus(n)) => {
                let (who, they) = self.who_would(players);
                let cards = number(n);
                format!("{who} may look at an additional {cards} cards each time {they} surveil")
            }
            (Replaced::Tokens { players, .. }, Rewrite::PlusTokenEach(token)) => {
                let under = if players == Players::You {
                    "your".to_owned()
                } else {
                    format!("{}'s", self.would_draw(players))
                };
                let token = self.tokens(token.0, Amount::ThatMany);
                format!(
                    "if one or more tokens would be created under {under} control, those tokens \
                     plus {token} are created instead"
                )
            }
            // "If you would create a Clue, Food, or Treasure token, instead create one of each."
            // With one token to create, "one of each" is that token: "If you would create a
            // Fish token, create a 3/3 blue Shark creature token instead."
            (Replaced::TokensOfSubtypes(subtypes), Rewrite::ReplaceWithTokens(tokens)) => {
                let names: Vec<String> = subtypes.iter().map(|s| s.name().to_owned()).collect();
                let kinds = list(&names, "or");
                if let [token] = tokens {
                    let token = self.tokens(token.0, Amount::Fixed(1));
                    format!("if you would create a {kinds} token, create {token} instead")
                } else {
                    format!("if you would create a {kinds} token, instead create one of each")
                }
            }
            (Replaced::ModularCounters(objects), Rewrite::Plus(n)) => {
                let kind = Kind::Permanent;
                let what = self.noun(*objects, kind).indefinite(kind);
                format!(
                    "if a modular triggered ability would put one or more +1/+1 counters on {what}, \
                     that many plus {} +1/+1 counters are put on it instead",
                    number(n)
                )
            }
            (Replaced::Enters { objects, .. }, Rewrite::EntersUntapped) => {
                let kind = Kind::Permanent;
                format!("{} enter untapped", self.noun(*objects, kind).plural(kind))
            }
            (
                Replaced::CoinFlips {
                    players,
                    first_each_turn,
                },
                Rewrite::WinFlips,
            ) => {
                let (who, they) = self.who_would(players);
                let flip = if players == Players::You {
                    "flip"
                } else {
                    "flips"
                };
                let when = if first_each_turn {
                    format!("the first time {who} {flip} one or more coins each turn")
                } else {
                    format!("if {who} would flip one or more coins")
                };
                format!("{when}, those coins come up heads and {they} win those flips")
            }
            (Replaced::CoinFlips { players, .. }, Rewrite::FlipTwoIgnoreOne) => {
                let (who, _) = self.who_would(players);
                format!("if {who} would flip a coin, instead flip two coins and ignore one")
            }
            (Replaced::Explore(objects), Rewrite::ScryFirst(n)) => self.scry_first(*objects, n),
            (Replaced::Explore(objects), Rewrite::ExploreTwice) => self.explore_twice(*objects),
            (Replaced::ControllerDiscardsByEffect, Rewrite::EffectDiscardToTop) => {
                "if an effect causes you to discard a card, discard it, but you may put it on top \
                 of your library instead of into your graveyard"
                    .to_owned()
            }
            (Replaced::Connive(objects), Rewrite::DrawFirst(n)) => self.draw_first(*objects, n),
            (Replaced::AllLoyaltyFromDamage(filter), Rewrite::LeaveOneLoyalty) => {
                let kind = Kind::Permanent;
                let whom = self.noun(*filter, kind).indefinite(kind);
                format!(
                    "if damage dealt to {whom} would result in all loyalty counters on it being \
                     removed, instead all but one of those counters are removed"
                )
            }
            (Replaced::DamageToThis, Rewrite::InsteadSacrificePermanents) => format!(
                "if damage would be dealt to {}, sacrifice that many permanents instead",
                self.this
            ),
            (Replaced::DamageToThis, Rewrite::DealAndClearPriorDamage) => format!(
                "if damage would be dealt to {}, instead that damage is dealt, but all other \
                 damage already dealt to it is healed",
                self.this
            ),
            // The callers pass the pairs above.
            _ => String::new(),
        }
    }

    /// "If a creature you control would explore, instead you scry 1, then that creature explores".
    fn scry_first(&mut self, explorers: Filter, n: u8) -> String {
        let kind = Kind::Permanent;
        let explorer = self.noun(explorers, kind).indefinite(kind);
        format!("if {explorer} would explore, instead you scry {n}, then that creature explores")
    }

    /// "If a creature you control would explore, instead it explores, then it explores again".
    fn explore_twice(&mut self, explorers: Filter) -> String {
        let kind = Kind::Permanent;
        let explorer = self.noun(explorers, kind).indefinite(kind);
        format!("if {explorer} would explore, instead it explores, then it explores again")
    }

    /// "If a creature you control would connive, instead you draw a card, then that creature
    /// connives".
    fn draw_first(&mut self, connivers: Filter, n: u8) -> String {
        let kind = Kind::Permanent;
        let conniver = self.noun(connivers, kind).indefinite(kind);
        let cards = if n == 1 {
            "a card".to_owned()
        } else {
            format!("{} cards", number(n))
        };
        format!(
            "if {conniver} would connive, instead you draw {cards}, then that creature connives"
        )
    }

    /// "If you would create one or more tokens, you may instead create that many [tokens] or that
    /// many [tokens]" ([`Replacement::may_create_instead`](crate::Replacement::may_create_instead)).
    fn tokens_instead(&mut self, tokens: &[crate::AddedToken]) -> String {
        let that_many: Vec<String> = (tokens.iter())
            .map(|token| self.tokens(token.0, Amount::ThatMany))
            .collect();
        format!(
            "if you would create one or more tokens, you may instead create {}",
            list(&that_many, "or")
        )
    }

    /// "If you would create one or more artifact tokens, instead create those tokens plus an
    /// additional Map token".
    fn token_beside(&mut self, players: Players, kinds: &str, token: &'static CardDef) -> String {
        let (who, _) = self.who_would(players);
        let token = self.tokens(token, Amount::Fixed(1));
        let token = token
            .strip_prefix("an ")
            .or_else(|| token.strip_prefix("a "))
            .unwrap_or(&token);
        let create = if players == Players::You {
            "instead create"
        } else {
            "they instead create"
        };
        format!(
            "if {who} would create one or more {kinds} tokens, {create} those tokens \
             plus an additional {token}"
        )
    }

    /// The player something would happen to, in the singular, and how the rest of the sentence
    /// refers to them.
    pub(in crate::render) fn who_would(&mut self, players: Players) -> (String, &'static str) {
        let they = if players == Players::You {
            "you"
        } else {
            "they"
        };
        (self.would_draw(players), they)
    }

    /// "If a player would begin an extra turn, that player skips that turn instead."
    pub(super) fn skipped_extra_turn(&mut self, players: Players) -> String {
        let (who, they) = self.who_would(players);
        let skips = if they == "you" {
            "you skip"
        } else {
            "that player skips"
        };
        format!("if {who} would begin an extra turn, {skips} that turn instead")
    }
}

/// "Twice", "three times".
fn times(n: u8) -> String {
    if n == 2 {
        "twice".to_owned()
    } else {
        format!("{} times", number(n))
    }
}

/// What a replacement does when it changes where an object goes.
pub(in crate::render) fn replacement_destination(zone: Zone) -> String {
    match zone {
        Zone::Exile => "exile it instead".to_owned(),
        zone @ (Zone::Library
        | Zone::Hand
        | Zone::Battlefield
        | Zone::Graveyard
        | Zone::Stack
        | Zone::Nowhere
        | Zone::Merged
        | Zone::Outside
        | Zone::Ante
        | Zone::Command) => {
            format!("put it into its owner's {} instead", zone_name(zone))
        }
    }
}

/// "If [what] would die, exile it instead."
pub(super) fn would_die(what: &str, instead: Zone) -> String {
    format!("if {what} would die, {}", replacement_destination(instead))
}

/// "If Darksteel Colossus would be put into a graveyard from anywhere, reveal Darksteel
/// Colossus and shuffle it into its owner's library instead."
pub(super) fn shuffled_instead(this: &str, zone: Zone) -> String {
    let place = match zone {
        Zone::Exile => "exile".to_owned(),
        Zone::Library
        | Zone::Hand
        | Zone::Battlefield
        | Zone::Graveyard
        | Zone::Stack
        | Zone::Nowhere
        | Zone::Merged
        | Zone::Outside
        | Zone::Ante
        | Zone::Command => with_article(zone_name(zone)),
    };
    format!(
        "if {this} would be put into {place} from anywhere, reveal {this} and shuffle it into its owner's library instead"
    )
}

/// The card types a choice of one offers: "a card type other than creature", "artifact, creature, or
/// enchantment" of a filter that lists them, or "a card type" of any other.
pub(super) fn card_type_among(among: &Filter) -> String {
    if let Filter::Not(&Filter::Types(types)) = *among {
        let left_out = super::super::words::types(types).join(" or ");
        format!("a card type other than {left_out}")
    } else if let Filter::Types(types) = *among {
        super::super::words::list(&super::super::words::types(types), "or")
    } else {
        "a card type".to_owned()
    }
}

/// "Elemental, Elf, or Goblin": the creature types a permanent is offered as it enters
/// ([`vellum_card::Replacement::creature_type_from`]).
pub(super) fn creature_type_among(among: &Filter) -> String {
    let (Filter::AnyOf(words) | Filter::All(words)) = *among else {
        return "a creature type".to_owned();
    };
    let names: Vec<String> = (words.iter())
        .filter_map(|word| match word {
            Filter::SubtypeWord(word) => Some(word.printed().name().to_owned()),
            _ => None,
        })
        .collect();
    super::super::words::list(&names, "or")
}

/// "Until end of turn, if one or more tokens would be created under your control, twice that many
/// of those tokens are created instead", or "each token that would be created under an opponent's
/// control this turn is created under your control instead" ([`Rewrite::CreateUnder`]).
pub(in crate::render) fn lasting_tokens(
    rewrite: Rewrite,
    duration: Duration,
    prefix: &str,
) -> String {
    if let Rewrite::CreateUnder(_) = rewrite {
        let (prefix, this_turn) = if duration == Duration::EndOfTurn {
            ("", " this turn")
        } else {
            (prefix, "")
        };
        return format!(
            "{prefix}each token that would be created under an opponent's control{this_turn} is \
             created under your control instead"
        );
    }
    let Rewrite::Multiply(n) = rewrite else {
        return String::new();
    };
    let times = times(n);
    format!(
        "{prefix}if one or more tokens would be created under your control, {times} that many of \
         those tokens are created instead"
    )
}

impl Ctx {
    /// "Another Dinosaur you control", of damage to each permanent but the one with the ability,
    /// or none for damage to anything else.
    pub(in crate::render) fn another(&mut self, matching: DamageMatch) -> Option<String> {
        let Some(Recipients::Permanents(Objects::Other(&Objects::All { filter, .. }))) =
            matching.to
        else {
            return None;
        };
        let kind = Kind::Permanent;
        Some(format!(
            "another {}",
            self.noun(filter, kind).singular(kind)
        ))
    }
}
