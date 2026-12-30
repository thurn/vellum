//! Templates for the choices of [`ChoiceEffect`] that act on a group of each player's: keeping
//! a number of them, exchanging the same number of each, or copying each.

use super::Ctx;
use super::filters::Kind;
use super::words::duration_suffix;
use crate::effect::{Amount, ChoiceEffect, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    #[allow(clippy::too_many_lines, reason = "one arm per choice")]
    pub(super) fn kept_or_copied(&mut self, choice: &ChoiceEffect) -> String {
        match *choice {
            ChoiceEffect::KeepAmountSacrificeRest {
                players,
                among,
                count,
            } => {
                let who = self.player(players);
                let nouns = self.noun(among, Kind::Permanent).plural(Kind::Permanent);
                let equal = if matches!(count, Amount::Fewest(..)) {
                    format!(
                        "the number of {nouns} controlled by the player who controls the fewest"
                    )
                } else {
                    self.amount(count)
                };
                format!(
                    "{who} chooses a number of {nouns} they control equal to {equal}, then \
                     sacrifices the rest"
                )
            }
            ChoiceEffect::ChooseParty(players) => {
                let theirs = if players == Players::You {
                    "you"
                } else {
                    "they"
                };
                let (choose, sacrifice) = if players == Players::You {
                    ("choose", "sacrifice")
                } else {
                    ("chooses", "sacrifices")
                };
                self.clause(players, (choose, choose), |_| {
                    format!(
                        "a party from among creatures {theirs} control, then {sacrifice} the rest"
                    )
                })
            }
            // "Each player discards cards the same way": as the keep of permanents before it.
            ChoiceEffect::KeepInHandDiscardRest {
                player: Players::EachPlayer,
                count: Amount::Fewest(..),
            } => "each player discards cards the same way".to_owned(),
            ChoiceEffect::KeepInHandDiscardRest { player, count } => {
                let count = self.amount(count);
                if player == Players::You {
                    format!("choose {count} cards in your hand and discard the rest")
                } else {
                    let who = self.player(player);
                    format!("{who} chooses {count} cards in their hand and discards the rest")
                }
            }
            ChoiceEffect::ExchangeChosenControl { among, .. } => {
                let nouns = self.noun(among, Kind::Permanent).plural(Kind::Permanent);
                format!(
                    "choose any number of {nouns} target player controls. choose the same number \
                     of {nouns} another target player controls. those players exchange control of \
                     those {nouns}"
                )
            }
            ChoiceEffect::CreateCopiesForControllers { of } => {
                let each = match of {
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter,
                    } => {
                        let noun = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
                        format!("{noun} on the battlefield")
                    }
                    other => self.objects(other),
                };
                format!(
                    "for each {each}, its controller creates a token that's a copy of that \
                     creature"
                )
            }
            ChoiceEffect::CreateCopyOfOne { .. } => {
                "create a token that's a copy of one of them".to_owned()
            }
            ChoiceEffect::ExilePiles { down, up, then } => {
                let down = super::words::number(down);
                let up = super::words::number(up);
                let tail = self.effect(then).join(". ");
                format!(
                    "exile the top {down} cards of your library in a face-down pile, then exile \
                     the top {up} cards of your library in a face-up pile. An opponent chooses one \
                     of those piles. Put that pile into your graveyard. Look at the cards in the \
                     other pile. {tail}"
                )
            }
            ChoiceEffect::MayCopyCardThatLeft {
                objects,
                matching,
                duration,
            } => {
                let who = self.objects(objects);
                let kind = Kind::Card(None);
                let card = self.noun(matching, kind).indefinite(kind);
                let lasting = duration_suffix(duration, &self.this);
                format!(
                    "you may have {who} become a copy of {card} from among those cards{lasting}"
                )
            }
            // "Exile cards from the top of your library until you exile cards with total mana value
            // 4 or greater."
            ChoiceEffect::ExileThroughValue {
                players: Players::You,
                threshold,
            } => {
                // "From among them": the group exiled is what the next clause names.
                self.plural = true;
                format!(
                    "exile cards from the top of your library until you exile cards with total \
                     mana value {threshold} or greater"
                )
            }
            ChoiceEffect::ExileThroughValue { players, threshold } => {
                let who = self.player(players);
                format!(
                    "{who} exiles cards from the top of their library until they have exiled \
                     cards with total mana value {threshold} or greater this way"
                )
            }
            ChoiceEffect::CastWithinOrHand { card, ceiling } => {
                let _ = card;
                let limit = self.amount(*ceiling);
                format!(
                    "you may cast that card without paying its mana cost if the spell's mana \
                     value is less than or equal to {limit}. Otherwise, put it into your hand"
                )
            }
            ChoiceEffect::CastCounteredInExile => {
                "you may cast that card without paying its mana cost".to_owned()
            }
            ChoiceEffect::DistinctByOpponents(filter) => {
                let kind = Kind::Card(None);
                let card = self.noun(*filter, kind).indefinite(kind);
                format!(
                    "starting with the next opponent in turn order, each opponent chooses {card} \
                     in your graveyard that hasn't been chosen"
                )
            }
            ChoiceEffect::DistinctByOpponentsAmong { filter, .. } => {
                let kind = Kind::Card(None);
                let card = self.noun(*filter, kind).singular(kind);
                format!(
                    "starting with the next opponent in turn order, each opponent chooses a \
                     different {card} from among them"
                )
            }
            ChoiceEffect::EachChoosesUnchosenOfOthers(filter) => {
                let kind = Kind::Permanent;
                let what = self.noun(filter, kind).indefinite(kind);
                format!(
                    "choose {what} you don't control, then each other player chooses {what} they \
                     don't control that hasn't been chosen this way"
                )
            }
            ChoiceEffect::EachChoosesCreatureTypeThenCards => {
                "each player chooses a creature type and any number of cards of that type in \
                 their graveyard"
                    .to_owned()
            }
            ChoiceEffect::PayItsReducedManaCostOrSacrifice { of, less } => {
                // "It" is there only if the instruction before put it there.
                if matches!(of, crate::Objects::Those) {
                    format!(
                        "if you do, sacrifice it unless you pay its mana cost reduced by \
                         {{{less}}}"
                    )
                } else {
                    let what = self.objects(of);
                    format!("sacrifice {what} unless you pay its mana cost reduced by {{{less}}}")
                }
            }
            ChoiceEffect::EachChoosesOwn { players, among } => {
                let who = self.player(players);
                let kind = Kind::Permanent;
                let what = self.noun(among, kind).indefinite(kind);
                self.plural = true;
                if what.contains("that player controls") || what.contains("they control") {
                    format!("{who} chooses {what}")
                } else {
                    format!("{who} chooses {what} they control")
                }
            }
            ChoiceEffect::EachMayChoosePermanent(filter) => {
                let kind = Kind::Permanent;
                let what = self.noun(filter, kind).indefinite(kind);
                self.plural = true;
                format!("starting with you, each player may choose {what}")
            }
            ChoiceEffect::ExilePair(first, second) => {
                let kind = Kind::Permanent;
                let first = self.noun(first, kind).indefinite(kind);
                let second = self.noun(second, kind).indefinite(kind);
                format!("you may exile {first} you control and {second} you control")
            }
            ChoiceEffect::PhaseOutUnchosen { keep, except } => {
                let keep = super::words::number(keep);
                let except = self.objects(except);
                format!(
                    "starting with you, each player chooses up to {keep} permanents they control. \
                     All permanents other than {except} that weren't chosen this way phase out"
                )
            }
            // "Each player sacrifices the creature they control with the greatest mana value unless
            // they pay that creature's mana cost."
            ChoiceEffect::PayItsManaCostOrSacrifice { players, among } => {
                let who = self.player(players);
                let kind = Kind::Permanent;
                if let Filter::GreatestOfController(crate::Stat::ManaValue, types) = among {
                    let noun = self.noun(Filter::Types(types), kind);
                    let (one, many) = (noun.singular(kind), noun.plural(kind));
                    format!(
                        "{who} sacrifices the {one} they control with the greatest mana value \
                         unless they pay that {one}'s mana cost. If two or more {many} a player \
                         controls are tied for greatest, that player chooses one"
                    )
                } else {
                    let one = self.noun(among, kind).indefinite(kind);
                    format!(
                        "{who} sacrifices {one} they control of their choice unless they pay its \
                         mana cost"
                    )
                }
            }
            ChoiceEffect::DiscardOrSacrifice { players, with_you } => {
                let who = self.player(players);
                self.done_this_way = Some("put into a graveyard");
                if with_you {
                    format!("you and {who} each discard a card or sacrifice a permanent")
                } else {
                    format!("{who} each discard a card or sacrifice a permanent")
                }
            }
            ChoiceEffect::SacrificeFromHitThenReveal => {
                "you may sacrifice one of them. If you do, reveal cards from the top of your \
                 library until you reveal a creature card that shares a creature type with the \
                 sacrificed creature. Put that card onto the battlefield and the rest on the \
                 bottom of your library in a random order"
                    .to_owned()
            }
            ChoiceEffect::KeepSharingWithChosen => {
                "for each player, you choose a creature that player controls. Then each player \
                 sacrifices all other creatures they control that don't share a creature type \
                 with the chosen creature they control"
                    .to_owned()
            }
            ChoiceEffect::UnlessSacrifices {
                count,
                filter,
                otherwise,
                ..
            } => {
                // The instruction first: it names the player that "they" then stands for.
                let otherwise = self.effect(otherwise).join(". ");
                let many = if count == Amount::Carried {
                    "that many".to_owned()
                } else {
                    self.amount(count)
                };
                let nouns = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                format!("{otherwise} unless they sacrifice {many} {nouns} of their choice")
            }
            // It says "creatures" for targets chosen one for each opponent, which is all a card
            // with this asks about.
            ChoiceEffect::ControllersMayHaveYouDraw { otherwise, .. } => {
                let otherwise = self.effect(otherwise).join(". ");
                let otherwise = otherwise.replace("return it ", "return that creature ");
                format!(
                    "for each opponent, choose up to one target creature that player controls, \
                     then {otherwise} unless its controller has you draw a card"
                )
            }
            _ => unreachable!("only the keeps, the exchange and the copies come here"),
        }
    }
}
