//! The keyword actions that Oracle text prints with reminder text: attached tokens, bolster, blight,
//! connive, endure, learn and clash.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{number, with_article};
use crate::ability::AbilityKind;
use crate::definition::FaceIx;
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::{CardDef, Subtype};

impl Ctx {
    /// "Create a Monster Role token attached to it. (If you control another Role on it, put
    /// that one into the graveyard. Enchanted creature gets +1/+1 and has trample.)": a Role
    /// is named by its name and subtype, and its reminder is the Role rule (see CR 303.7a)
    /// and the token's own abilities other than enchant creature. On several objects it is "for
    /// each creature your opponents control, create a Cursed Role token attached to it".
    pub(super) fn create_attached(
        &mut self,
        player: Players,
        token: &'static CardDef,
        to: Objects,
    ) -> String {
        let role = token
            .faces
            .first()
            .is_some_and(|face| face.subtypes.read(&self.words).contains(Subtype::Role));
        let named = if role {
            format!("{} Role token", token.name)
        } else {
            token.name.to_owned()
        };
        let aura = if role {
            None
        } else {
            Self::named_aura_token(token)
        };
        let (article, has) = match aura {
            Some((article, has)) => (article, Some(has)),
            None => (with_article(&named), None),
        };
        let (each, host) = if self.is_plural(to) {
            let (each, one) = self.for_each_named(to);
            (format!("for each {each}, "), one.to_owned())
        } else {
            (String::new(), self.objects(to))
        };
        let clause = self.clause(player, ("create", "creates"), |_| {
            format!("{article} attached to {host}")
        });
        let clause = format!("{each}{clause}");
        if let Some(has) = has {
            return format!("{clause}. {has}");
        }
        if !role {
            return clause;
        }
        let abilities: Vec<String> = token
            .faces
            .first()
            .into_iter()
            .flat_map(|face| face.abilities)
            .filter(|ability| ability.kind() != AbilityKind::Spell)
            .map(|ability| super::super::card::render_ability_of(token, FaceIx::FRONT, ability))
            .collect();
        format!(
            "{clause}. (If you control another Role on it, put that one into the graveyard. {})",
            abilities.join(" ")
        )
    }

    /// "Bolster 2. (Choose a creature with the least toughness among creatures you control and
    /// put two +1/+1 counters on it.)": the count as a numeral, and in the reminder spelled out.
    pub(super) fn bolster(&mut self, player: Players, count: Amount) -> String {
        let clause = self.clause(player, ("bolster", "bolsters"), |c| c.amount(count));
        // "Bolster 2. The chosen creature gains trample until end of turn."
        self.bolstered = true;
        let counters = match (player, count) {
            (Players::You, Amount::Fixed(1)) => "a +1/+1 counter".to_owned(),
            (Players::You, Amount::Fixed(n)) => {
                format!("{} +1/+1 counters", number(n))
            }
            _ => return clause,
        };
        format!(
            "{clause}. (Choose a creature with the least toughness among creatures you control \
             and put {counters} on it.)"
        )
    }

    /// "Blight 2. (To blight 2, put two -1/-1 counters on a creature you control.)" (see
    /// CR 701.68a), and the bare verb for another player or a count that is not a number.
    /// "[Player] mills a card, then repeats this process until a [filter] card or X cards have
    /// been put into their graveyard this way, whichever comes first."
    pub(super) fn mill_until(&mut self, player: Players, filter: &Filter, most: Amount) -> String {
        let first = self.clause(player, ("mill", "mills"), |_| "a card".to_owned());
        let kind = Kind::Card(None);
        let wanted = self.noun(*filter, kind).indefinite(kind);
        let most = self.amount(most);
        format!(
            "{first}, then repeats this process until {wanted} or {most} cards have been put into \
             their graveyard this way, whichever comes first"
        )
    }

    pub(super) fn blight(&mut self, player: Players, count: Amount) -> String {
        let clause = self.clause(player, ("blight", "blights"), |c| c.amount(count));
        self.blighted = true;
        let counters = match (player, count) {
            (Players::You, Amount::Fixed(1)) => "a -1/-1 counter".to_owned(),
            (Players::You, Amount::Fixed(n)) => {
                format!("{} -1/-1 counters", number(n))
            }
            _ => return clause,
        };
        let Amount::Fixed(n) = count else {
            return clause;
        };
        format!("{clause}. (To blight {n}, put {counters} on a creature you control.)")
    }

    /// "This creature connives. (Draw a card, then discard a card. If you discarded a nonland
    /// card, put a +1/+1 counter on this creature.)", "target attacking creature connives X":
    /// the count is said only when it is not one.
    pub(super) fn connive(&mut self, objects: Objects, count: Amount) -> String {
        let verb = if self.is_plural(objects) {
            "connive"
        } else {
            "connives"
        };
        let who = self.objects(objects);
        let clause = if matches!(count, Amount::Fixed(1)) {
            format!("{who} {verb}")
        } else {
            format!("{who} {verb} {}", self.amount(count))
        };
        let reminder = match (objects, count) {
            (Objects::This, Amount::Fixed(1)) => {
                "Draw a card, then discard a card. If you discarded a nonland card, put a \
                 +1/+1 counter on this creature."
                    .to_owned()
            }
            (_, Amount::Fixed(n)) if n > 1 => {
                let n = number(n);
                let it = if objects == Objects::This {
                    "this creature"
                } else {
                    "that creature"
                };
                format!(
                    "Draw {n} cards, then discard {n} cards. Put a +1/+1 counter on {it} for \
                     each nonland card discarded this way."
                )
            }
            (_, Amount::X) => "Draw X cards, then discard X cards. Put a +1/+1 counter on \
                               that creature for each nonland card discarded this way."
                .to_owned(),
            _ => return clause,
        };
        format!("{clause}. ({reminder})")
    }

    /// "This creature endures 2. (Put two +1/+1 counters on it or create a 2/2 white Spirit
    /// creature token.)": the count as a numeral, and in the reminder spelled out. Another
    /// amount is "X, where X is [amount]".
    pub(super) fn endure(&mut self, objects: Objects, count: Amount) -> String {
        let verb = if self.is_plural(objects) {
            "endure"
        } else {
            "endures"
        };
        // The trigger has just named the object it is about.
        let who = if objects == Objects::TriggeredOn {
            "it".to_owned()
        } else {
            self.objects(objects)
        };
        let Amount::Fixed(n) = count else {
            return if count == Amount::X {
                format!("{who} {verb} X")
            } else {
                format!("{who} {verb} X, where X is {}", self.amount(count))
            };
        };
        let counters = if n == 1 {
            "a +1/+1 counter".to_owned()
        } else {
            format!("{} +1/+1 counters", number(n))
        };
        let token = with_article(&format!("{n}/{n}"));
        format!(
            "{who} {verb} {n}. (Put {counters} on it or create {token} white Spirit creature token.)"
        )
    }

    /// "Learn. (You may reveal a Lesson card you own from outside the game and put it into
    /// your hand, or discard a card to draw a card.)", Sparring Regimen's printed reminder.
    pub(super) fn learn(&mut self, player: Players) -> String {
        let clause = self.clause(player, ("learn", "learns"), |_| String::new());
        if player != Players::You {
            return clause;
        }
        format!(
            "{clause}. (You may reveal a Lesson card you own from outside the game and put it \
             into your hand, or discard a card to draw a card.)"
        )
    }

    /// "Clash with an opponent": an opponent, of whom the clasher chooses one. The reminder
    /// text, "(Each clashing player reveals the top card of their library, then puts that card
    /// on their choice of the top or bottom. A player wins if their card had a greater mana
    /// value.)", ends the whole ability on the cards that print it, so the clause has none.
    pub(super) fn clash(&mut self, opponent: Players) -> String {
        let who = match opponent {
            Players::EachOpponent => "an opponent".to_owned(),
            _ => self.player(opponent),
        };
        self.clause(Players::You, ("clash", "clashes"), |_| {
            format!("with {who}")
        })
    }
}
