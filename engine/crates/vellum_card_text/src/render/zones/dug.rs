//! The pick among looked-at cards of a [`crate::Taken::Choose`], and the two picks made of one
//! look.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::moves::dig_rest_place;
use super::super::words::number;
use crate::effect::{Amount, Choose, LibraryRest, Players, PutTo, Quality};
use crate::filter::Filter;

impl Ctx {
    /// The pick of a [`crate::Taken::Choose`] that no older wording covers: "put up to two
    /// creature cards with mana value 3 or less from among them onto the battlefield", "you
    /// may put a land card from among them onto the battlefield tapped", "exile any number of
    /// them".
    pub(in crate::render) fn dig_choose(&mut self, player: Players, choose: Choose) -> String {
        self.dig_choose_up_to(player, choose, None)
    }

    /// [`Self::dig_choose`] of at most `amount` cards: "up to X artifact and/or creature cards".
    pub(in crate::render) fn dig_choose_amount(
        &mut self,
        player: Players,
        choose: Choose,
        amount: Amount,
    ) -> String {
        // Two, so the words are plural.
        let choose = Choose { count: 2, ..choose };
        let amount = self.amount(amount);
        self.dig_choose_up_to(player, choose, Some(&amount))
    }

    fn dig_choose_up_to(&mut self, player: Players, choose: Choose, most: Option<&str>) -> String {
        let kind = Kind::Card(None);
        let one_at_most = choose.count == 1 && choose.up_to;
        if one_at_most {
            self.may = true;
        }
        let verb = match choose.to {
            PutTo::Hand { reveal: true } | PutTo::RevealOnTop => ("reveal", "reveals"),
            PutTo::Exile => ("exile", "exiles"),
            PutTo::BattlefieldFaceDown(way) => way.verbs(),
            PutTo::Hand { reveal: false }
            | PutTo::Battlefield { .. }
            | PutTo::BattlefieldMayTransform
            | PutTo::BattlefieldLandsTapped
            | PutTo::LandsTappedElseHand
            | PutTo::BattlefieldUnderYours { .. }
            | PutTo::BattlefieldAttachedTo(_)
            | PutTo::BattlefieldAttacking
            | PutTo::CastFreeOrBottom
            | PutTo::BattlefieldOrHand { .. }
            | PutTo::BattlefieldOrHandIf { .. }
            | PutTo::MayEnterMatchingElseHand(_)
            | PutTo::BattlefieldIfElseHand(_)
            | PutTo::BattlefieldWithCounter(_)
            | PutTo::LibraryBottom
            | PutTo::Graveyard => ("put", "puts"),
        };
        self.clause(player, verb, |c| {
            let cards = if choose.filter == Filter::Any {
                match (choose.count, choose.up_to) {
                    (u8::MAX, up) => if up {
                        "any number of them"
                    } else {
                        "all of them"
                    }
                    .to_owned(),
                    (1, _) => "one of them".to_owned(),
                    (n, true) => format!(
                        "up to {} of them",
                        most.map_or_else(|| number(n), str::to_owned)
                    ),
                    (n, false) => format!("{} of them", number(n)),
                }
            } else {
                let noun = c.noun(choose.filter, kind);
                let cards = match (choose.count, choose.up_to) {
                    (u8::MAX, true) => format!("any number of {}", noun.any_of_them(kind)),
                    (u8::MAX, false) => format!("all {}", noun.plural(kind)),
                    (1, _) => noun.indefinite(kind),
                    (n, true) => {
                        let most = most.map_or_else(|| number(n), str::to_owned);
                        format!("up to {most} {}", noun.plural(kind))
                    }
                    (n, false) => format!("{} {}", number(n), noun.plural(kind)),
                };
                let different = match choose.different {
                    Some(Quality::Name) => " with different names",
                    Some(Quality::Power) => " with different powers",
                    // The definition check refuses the others.
                    Some(_) | None => "",
                };
                format!("{cards}{different} from among them")
            };
            let them = if choose.count == 1 { "it" } else { "them" };
            match choose.to {
                PutTo::Hand { reveal: true } => {
                    let put = c.verb("put", "puts");
                    format!(
                        "{cards} and {put} {them} into {} hand",
                        c.possessive(player)
                    )
                }
                PutTo::BattlefieldFaceDown(way) if !way.enter_together() => cards,
                PutTo::Exile => cards,
                to @ (PutTo::Hand { reveal: false }
                | PutTo::Battlefield { .. }
                | PutTo::BattlefieldMayTransform
                | PutTo::BattlefieldLandsTapped
                | PutTo::LandsTappedElseHand
                | PutTo::BattlefieldFaceDown(_)
                | PutTo::BattlefieldUnderYours { .. }
                | PutTo::BattlefieldAttachedTo(_)
                | PutTo::BattlefieldAttacking
                | PutTo::CastFreeOrBottom
                | PutTo::BattlefieldOrHand { .. }
                | PutTo::BattlefieldOrHandIf { .. }
                | PutTo::MayEnterMatchingElseHand(_)
                | PutTo::BattlefieldIfElseHand(_)
                | PutTo::BattlefieldWithCounter(_)
                | PutTo::LibraryBottom
                | PutTo::RevealOnTop
                | PutTo::Graveyard) => format!("{cards} {}", c.put_to(player, to)),
            }
        })
    }

    /// "You may put one of them into your hand. Then put any number of land cards from among them
    /// onto the battlefield tapped and the rest into your graveyard."
    pub(in crate::render) fn dig_twice(
        &mut self,
        player: Players,
        looks: String,
        first: Choose,
        then: Choose,
        rest: LibraryRest,
        look: Amount,
    ) -> Vec<String> {
        // "You may put a creature card and/or a land card from among them into your hand."
        let one = |pick: Choose| {
            pick.count == 1 && pick.up_to && matches!(pick.to, PutTo::Hand { reveal: false })
        };
        if one(first) && one(then) {
            self.may = true;
            let takes = self.clause(player, ("put", "puts"), |c| {
                let card = Kind::Card(None);
                let [a, b] =
                    [first.filter, then.filter].map(|filter| c.noun(filter, card).indefinite(card));
                let library = c.possessive(player);
                format!("{a} and/or {b} from among them into {library} hand")
            });
            let rest = dig_rest_place(rest, &self.possessive(player));
            return vec![looks, takes, format!("put the rest {rest}")];
        }
        // Two exact picks of all the cards leave no rest: "Exile one of them and put the other
        // into your hand."
        if let (Amount::Fixed(2), Choose { count: 1, .. }, Choose { count: 1, .. }) =
            (look, first, then)
            && !first.up_to
            && !then.up_to
            && first.filter == Filter::Any
            && then.is_into_hand()
        {
            let first = self.dig_choose(player, first);
            let put = self.verb("put", "puts");
            let hand = self.put_to(player, then.to);
            return vec![looks, format!("{first} and {put} the other {hand}")];
        }
        // Three exact picks of all the cards: "Put one of them into your hand, put one of them on
        // the bottom of your library, and exile one of them."
        if then.to == PutTo::LibraryBottom && rest == LibraryRest::Exile {
            let first = self.dig_choose(player, first);
            let then = self.dig_choose(player, then);
            let exile = self.verb("exile", "exiles");
            return vec![looks, format!("{first}, {then}, and {exile} one of them")];
        }
        let first = self.dig_choose(player, first);
        let then = self.dig_choose(player, then);
        let rest = dig_rest_place(rest, &self.possessive(player));
        vec![looks, first, format!("then {then} and the rest {rest}")]
    }

    /// "You may put a land card from among them onto the battlefield tapped. If you don't, put a
    /// card from among them into your hand. Put the rest on the bottom of your library in a
    /// random order."
    pub(in crate::render) fn dig_else(
        &mut self,
        player: Players,
        looks: String,
        first: Choose,
        otherwise: Choose,
        rest: LibraryRest,
    ) -> Vec<String> {
        let first = self.dig_choose(player, first);
        let otherwise = if otherwise.is_into_hand() && otherwise.count == 1 {
            format!(
                "put a card from among them into {} hand",
                self.possessive(player)
            )
        } else {
            self.dig_choose(player, otherwise)
        };
        let rest = dig_rest_place(rest, &self.possessive(player));
        vec![
            looks,
            first,
            format!("if you don't, {otherwise}"),
            format!("put the rest {rest}"),
        ]
    }
}
