//! Die rolls and their results tables, and coins flipped together.

use super::Ctx;
use super::words::{number, plural, with_article};
use crate::effect::{
    Amount, ChoiceEffect, CoinFlips, Comparison, Condition, DieResult, Effect, NextTime, Objects,
    PaidAmount, Parity, Players, Recipients, Roll, Stop,
};
use crate::{Duration, KeywordEffect, Modification, PtSigns};

/// "Whenever you roll one or more dice", or with a `natural` result, "when you roll a natural 20".
/// `rolls` is who rolls and the verb: "you roll".
pub(super) fn rolled(rolls: &str, natural: Option<u8>) -> String {
    match natural {
        Some(n) => format!("when {rolls} a natural {n}"),
        None => format!("whenever {rolls} one or more dice"),
    }
}

/// A result as it is rolled: "a 6", "an 8".
pub(super) fn a_result(n: i64) -> String {
    let article = if n == 8 || n == 11 || n == 18 || (80..90).contains(&n) {
        "an"
    } else {
        "a"
    };
    format!("{article} {n}")
}

/// "Whenever you roll a 1 or 2", of two results, or "whenever you roll a result from 2 to 5".
pub(super) fn rolled_in_range(rolls: &str, min: i64, max: i64) -> String {
    if max == min {
        format!("whenever {rolls} {}", a_result(min))
    } else if max == min + 1 {
        format!("whenever {rolls} {} or {max}", a_result(min))
    } else {
        format!("whenever {rolls} a result from {min} to {max}")
    }
}

/// "Mana from Treasures spent to activate this ability" ([`PaidAmount::ActivationManaFrom`]).
pub(super) fn mana_from(from: crate::Subtype) -> String {
    let sources = plural(from.name());
    format!("mana from {sources} spent to activate this ability")
}

/// "The amount of mana from Treasures spent to activate this ability."
pub(super) fn activation_mana(from: crate::Subtype) -> String {
    format!("the amount of {}", mana_from(from))
}

/// `amount` of what is done for one flip, where the instruction does it for all of them at once.
fn for_one(amount: Amount) -> Amount {
    if amount == Amount::ThatMany {
        Amount::Fixed(1)
    } else if let Amount::Times(n, &Amount::ThatMany) = amount {
        Amount::Fixed(n)
    } else {
        amount
    }
}

/// The results a row covers, as a card prints them: "1—9", "20" or "15+" (see CR 706.3a).
fn range(row: &DieResult) -> String {
    match (row.low, row.high) {
        (low, u8::MAX) => format!("{low}+"),
        (low, high) if low == high => low.to_string(),
        (low, high) => format!("{low}\u{2014}{high}"),
    }
}

impl Ctx {
    /// "Choose a number between 1 and 5. Flip that many coins. For each flip you win, draw a card.
    /// For each flip you lose, it deals 2 damage to you. If you won five flips this way, ..."
    pub(super) fn flip_coins(&mut self, flips: &CoinFlips) -> String {
        let CoinFlips { min, max, .. } = *flips;
        if flips.faces_only
            && let Some(n) = flips.fixed()
            && let Effect::Repeat {
                body: &Effect::Keyword(&KeywordEffect::NextTime(NextTime::SkipTurn(player))),
                stop: Stop::Times(Amount::ThatMany),
                ..
            } = *flips.per_win
        {
            // "Flip five coins. Target opponent skips their next X turns, where X is ...".
            let skips = self.clause(player, ("skip", "skips"), |c| {
                format!("{} next X turns", c.possessive(player))
            });
            return format!(
                "flip {} coins. {}, where X is the number of coins that came up heads",
                number(n),
                super::words::capitalized(&skips)
            );
        }
        let won = self.for_each_flip(flips.per_win);
        if flips.faces_only && flips.fixed() == Some(1) {
            return self.one_coin(&won, flips.per_lose);
        }
        let mut text = match flips.fixed() {
            Some(n) => format!("flip {} coins", super::words::number(n)),
            None => format!("choose a number between {min} and {max}. Flip that many coins"),
        };
        if flips.faces_only {
            let once = match *flips.per_win {
                Effect::Repeat {
                    body,
                    stop: Stop::Times(Amount::ThatMany),
                    ..
                } => self.effect(body).join(". "),
                _ => won,
            };
            return format!("{text}. {once} for each coin that comes up heads");
        }
        text.push_str(". For each flip you win, ");
        text.push_str(&won);
        if !matches!(flips.per_lose, Effect::Sequence([])) {
            text.push_str(". For each flip you lose, ");
            text.push_str(&self.for_each_flip(flips.per_lose));
        }
        if let Some((n, effect)) = flips.if_all_won {
            let then = self.effect(effect).join(". ");
            let n = super::words::number(n);
            for part in [". If you won ", &n, " flips this way, ", &then] {
                text.push_str(part);
            }
        }
        text
    }

    /// "Flip a coin. If it comes up heads, ... If it comes up tails, ...": one coin counted by
    /// its face, which has neither a winner nor a loser (CR 705.2).
    fn one_coin(&mut self, heads: &str, tails: &Effect) -> String {
        let mut text = format!("flip a coin. If it comes up heads, {heads}");
        if !matches!(tails, Effect::Sequence([])) {
            let mut tails = self.for_each_flip(tails).replace(
                ". you may choose new targets",
                " and you may choose new targets",
            );
            // The heads side names the spell, which the tails side must name again.
            if heads.contains(" spell") {
                tails = tails.replacen("copy it ", "copy that spell ", 1);
            }
            text.push_str(". If it comes up tails, ");
            text.push_str(&tails);
        }
        text
    }

    /// "Flip two coins. If both coins come up heads, ... If both coins come up tails, ..."
    /// ([`ChoiceEffect::FlipPair`](crate::effect::ChoiceEffect::FlipPair)).
    pub(super) fn flip_pair(&mut self, both_heads: &Effect, both_tails: &Effect) -> String {
        let heads = self.effect(both_heads).join(". ");
        let tails = self.effect(both_tails).join(". ");
        format!(
            "flip two coins. If both coins come up heads, {heads}. If both coins come up tails, \
             {tails}"
        )
    }

    /// "You and target opponent each flip a coin. ... Repeat this process until both players'
    /// coins come up heads on the same flip."
    /// ([`ChoiceEffect::FlipUntilAllHeads`](crate::effect::ChoiceEffect::FlipUntilAllHeads)).
    pub(super) fn mana_clash(&mut self, with: Players, damage: u8) -> String {
        let with = self.player(with);
        let this = self.this_word();
        format!(
            "you and {with} each flip a coin. {this} deals {damage} damage to each player whose \
             coin comes up tails. Repeat this process until both players' coins come up heads on \
             the same flip"
        )
    }

    /// "Flip a coin for each opponent you have. For each flip you win, draw a card. For each flip
    /// you lose, this creature deals 3 damage to that player."
    pub(super) fn flip_for_opponents(&mut self, won: &Effect, lost: &Effect) -> String {
        let won = self.for_each_flip(won);
        let lost = match *lost {
            Effect::DealDamage {
                to: Recipients::Players(Players::Unpaid),
                amount: Amount::Fixed(n),
            } => format!("{} deals {n} damage to that player", self.this),
            _ => self.for_each_flip(lost),
        };
        format!(
            "flip a coin for each opponent you have. For each flip you win, {won}. For each flip \
             you lose, {lost}"
        )
    }

    /// What is done for each flip won or lost, or each result of a tally, said of one.
    fn for_each_flip(&mut self, effect: &Effect) -> String {
        let one = match *effect {
            Effect::Draw { player, count } => Effect::Draw {
                player,
                count: for_one(count),
            },
            Effect::DealDamage { to, amount } => Effect::DealDamage {
                to,
                amount: for_one(amount),
            },
            Effect::CreateTokens {
                player,
                token,
                count,
                arrival,
            } => Effect::CreateTokens {
                player,
                token,
                count: for_one(count),
                arrival,
            },
            Effect::AddCounters {
                objects,
                kind,
                count,
            } => Effect::AddCounters {
                objects,
                kind,
                count: for_one(count),
            },
            other => other,
        };
        self.effect(&one).join(". ")
    }

    /// "Roll a d20." and then its results table a row to a line, as the card prints it:
    /// "1—9 | Draw a card." (see CR 706.3a), with "N+" for a row with no upper end.
    pub(super) fn roll_die(&mut self, roll: Roll) -> String {
        let Roll {
            player,
            dice,
            sides,
            subtract,
            zero_or_less,
            results,
        } = roll;
        if let Some(&dice) = dice {
            return self.roll_several(*player, dice, sides, results);
        }
        let mut text = self.clause(*player, ("roll", "rolls"), |_| format!("a d{sides}"));
        if let Some(amount) = subtract {
            text.push_str(" and subtract ");
            text.push_str(&self.amount(*amount));
        }
        if !zero_or_less.is_empty() {
            let clauses = self.effect(&Effect::Sequence(zero_or_less));
            text.push_str(". If the result is 0 or less, ");
            text.push_str(&clauses.join(". "));
        }
        if results.is_empty() {
            return text;
        }
        // A lone result is no table: "Roll a four-sided die. If the result is 1, ...".
        // The rows with nothing to do are the results the card says nothing of.
        let mut said = results.iter().filter(|row| !row.effect.is_empty());
        if let (Some(row), None) = (said.next(), said.next())
            && row.low == row.high
            && row.each.is_none()
            && row.times.is_none()
            && subtract.is_none()
            && zero_or_less.is_empty()
        {
            let die = format!("{}-sided die", super::words::number(sides));
            let rolled = self.clause(*player, ("roll", "rolls"), |_| {
                super::words::with_article(&die)
            });
            let effect = super::abilities::sentences(&self.effect(&Effect::Sequence(row.effect)));
            return format!(
                "{rolled}. If the result is {}, {}",
                row.low,
                super::words::uncapitalized(&effect)
            );
        }
        if !text.ends_with('.') {
            text.push('.');
        }
        text.push_str(&self.result_rows(results));
        text
    }

    /// "Roll to visit your Attractions."
    pub(super) fn roll_to_visit(&mut self, players: Players) -> String {
        let whose = self.possessive(players);
        self.clause(players, ("roll", "rolls"), |_| {
            format!("to visit {whose} Attractions")
        })
    }

    /// "Claim the prize!", and the prize in a paragraph of its own (see CR 702.159b).
    pub(super) fn claim_prize(&mut self, prize: &Effect) -> String {
        let prize = super::abilities::sentences(&self.effect(prize));
        // Whatever holds the instruction ends its last sentence.
        format!("claim the prize!\nPrize — {}", prize.trim_end_matches('.'))
    }

    /// A results table, each row on a line of its own: "\n1—9 | Draw a card.".
    pub(super) fn result_rows(&mut self, results: &[DieResult]) -> String {
        let mut text = String::new();
        for row in results {
            let effect = super::abilities::sentences(&self.effect(&Effect::Sequence(row.effect)));
            for part in ["\n", &range(row), " | ", &effect] {
                text.push_str(part);
            }
        }
        text
    }

    /// "You may cast up to X instant and/or sorcery spells from among cards exiled this way without
    /// paying their mana costs. 1—9 | X is one. 10—19 | X is two.": a table whose rows differ only in
    /// how many spells they let a player cast says what they share first.
    fn casts_up_to_x(&mut self, results: &[DieResult]) -> Option<String> {
        let mut said = None;
        let mut rows = String::new();
        for row in results {
            let [
                Effect::MayCastUpTo {
                    player,
                    cards,
                    terms,
                    max,
                },
            ] = *row.effect
            else {
                return None;
            };
            let most = number(max.spells);
            let offer = self.cast_up_to(player, cards, *terms, max).join(". ");
            let offer = offer.replacen(&format!("up to {most} "), "up to X ", 1);
            if *said.get_or_insert_with(|| offer.clone()) != offer {
                return None;
            }
            for part in ["\n", &range(row), " | X is ", &most, "."] {
                rows.push_str(part);
            }
        }
        Some(super::abilities::sentences(&[said?]) + &rows)
    }

    /// "Roll five six-sided dice and store those results on it."
    pub(super) fn store_rolls(&mut self, object: Objects, count: u8, sides: u8) -> String {
        let dice = format!("{} {}-sided dice", number(count), number(sides));
        format!(
            "roll {dice} and store those results on {}",
            self.objects(object)
        )
    }

    /// "You may reroll any number of this creature's stored results."
    pub(super) fn reroll_stored(&mut self, object: Objects) -> String {
        let whose = self.objects_possessive(object);
        format!("you may reroll any number of {whose} stored results")
    }

    /// "Roll X six-sided dice. For each odd result, ... For each even result, ..." A row does
    /// for all its results at once what it says of one, as coins flipped together do.
    fn roll_several(
        &mut self,
        player: Players,
        dice: Amount,
        sides: u8,
        results: &[DieResult],
    ) -> String {
        let faces = number(sides);
        let rolled =
            if let Amount::Plus(1, &Amount::Paid(PaidAmount::ActivationManaFrom(from))) = dice {
                // "Roll a six-sided die plus an additional six-sided die for each mana from Treasures
                // spent to activate this ability."
                format!(
                    "{} plus an additional {faces}-sided die for each {}",
                    with_article(&format!("{faces}-sided die")),
                    mana_from(from)
                )
            } else {
                self.count_of(
                    dice,
                    &format!("{faces}-sided die"),
                    &format!("{faces}-sided dice"),
                )
            };
        let mut text = self.clause(player, ("roll", "rolls"), |_| rolled);
        if results.iter().any(|row| row.each == Some(Parity::Any)) {
            text.push_str(&self.each_result_rows(results));
            return text;
        }
        for row in results {
            if let Some(times) = row.times {
                let effect = self.effect(&Effect::Sequence(row.effect)).join(". ");
                let times = number(times);
                let result = row.low.to_string();
                for part in [
                    ". If you rolled ",
                    &result,
                    " exactly ",
                    &times,
                    " times, ",
                    &effect,
                ] {
                    text.push_str(part);
                }
                continue;
            }
            let parity = match row.each {
                Some(Parity::Odd) => "odd",
                _ => "even",
            };
            let effect = match row.effect {
                [one] => self.for_each_flip(one),
                several => self.effect(&Effect::Sequence(several)).join(". "),
            };
            for part in [". For each ", parity, " result, ", &effect] {
                text.push_str(part);
            }
        }
        text
    }

    /// "Choose one result. This deals damage equal to that result to each creature. Then create a
    /// number of Treasure tokens equal to the other result"
    /// ([`ChoiceEffect::AssignPair`]).
    /// The sentences after a roll whose rows read the value of each result: "For each result of
    /// 1, ...", "For each different result, ..." and "If you rolled doubles, ...". The keywords
    /// that other values give are one sentence, with a bulleted line for each value after the
    /// text, as Celebr-8000 prints them.
    fn each_result_rows(&mut self, results: &[DieResult]) -> String {
        let mut text = String::new();
        let mut indicated = String::new();
        for row in results {
            let every = row.low == 0 && row.high == u8::MAX;
            let sentence = match *row.effect {
                [
                    Effect::Modify {
                        objects: Objects::This,
                        modifications: &[Modification::AddKeywords(gained)],
                        duration: Duration::EndOfTurn,
                    },
                ] if !every => {
                    if indicated.is_empty() {
                        text.push_str(
                            ". For each other result, it gains the indicated ability until end of turn",
                        );
                    }
                    let gained = super::words::keywords(gained).join(" and ");
                    for part in ["\n• ", &row.low.to_string(), " — ", &gained] {
                        indicated.push_str(part);
                    }
                    continue;
                }
                [
                    Effect::If {
                        condition: Condition::RolledDoubles,
                        then:
                            &Effect::Modify {
                                objects: Objects::This,
                                modifications: &[Modification::AddKeywords(gained)],
                                duration: Duration::EndOfTurn,
                            },
                        otherwise: None,
                    },
                ] => format!(
                    "If you rolled doubles, it also gains {} until end of turn",
                    super::words::keywords(gained).join(" and ")
                ),
                [one] => {
                    let value = if every {
                        "different result".to_owned()
                    } else {
                        format!("result of {}", row.low)
                    };
                    format!("For each {value}, {}", self.for_each_result(&one))
                }
                _ => self.effect(&Effect::Sequence(row.effect)).join(". "),
            };
            text.push_str(". ");
            text.push_str(&sentence);
        }
        if !indicated.is_empty() {
            text.push('.');
            text.push_str(&indicated);
        }
        text
    }

    /// What is done for each result of a value, or for each different value, said of one.
    fn for_each_result(&mut self, effect: &Effect) -> String {
        match *effect {
            Effect::CreateTokens {
                player,
                token,
                count: Amount::DistinctDieResults,
                arrival,
            } => self
                .effect(&Effect::CreateTokens {
                    player,
                    token,
                    count: Amount::Fixed(1),
                    arrival,
                })
                .join(". "),
            Effect::Modify {
                objects,
                modifications:
                    &[
                        Modification::ModifyPtBy {
                            power: &Amount::ThatMany,
                            toughness: &Amount::ThatMany,
                            signs: PtSigns::Plus,
                        },
                    ],
                duration: Duration::EndOfTurn,
            } => format!("{} gets +1/+1 until end of turn", self.objects(objects)),
            _ => self.for_each_flip(effect),
        }
    }

    pub(super) fn assign_pair(&mut self, first: &Effect, other: &Effect) -> String {
        let outer = self.result.replace("that result");
        let first = super::abilities::sentences(&self.effect(first));
        self.result = Some("the other result");
        let other = self.effect(other).join(". ");
        self.result = outer;
        format!("choose one result. {first} Then {other}")
    }

    /// "Each player rolls a d20." or "roll two d20 and ignore all but the highest roll and add
    /// [bonus]", then what follows from the results
    /// ([`ChoiceEffect::RollGroup`](crate::effect::ChoiceEffect::RollGroup)).
    pub(super) fn roll_group(
        &mut self,
        players: Players,
        (count, sides, highest_only): (Amount, u8, bool),
        bonus: Amount,
        then: &'static [Effect],
    ) -> String {
        let die = format!("d{sides}");
        let rolled = match count {
            // "Roll a d20 for each player being attacked".
            Amount::PlayersWho(..) => {
                let each = self.count_of(count, &die, &format!("{die}s"));
                each.replacen(&format!("X {die}s"), &format!("a {die}"), 1)
            }
            _ => self.count_of(count, &die, &die),
        };
        let mut text = self.clause(players, ("roll", "rolls"), |_| rolled);
        if highest_only {
            text.push_str(if count == Amount::Fixed(2) {
                " and ignore the lower roll"
            } else {
                " and ignore all but the highest roll"
            });
        }
        if bonus != Amount::Fixed(0) {
            text.push_str(" and add ");
            text.push_str(&self.amount(bonus));
        }
        let (then, table) = match then {
            [
                before @ ..,
                Effect::Choice(ChoiceEffect::ResultTable(results)),
            ] => (before, Some(*results)),
            _ => (then, None),
        };
        if !then.is_empty() {
            // "Where X is the total of those results": the number the next instructions read is
            // the sum of several dice.
            let summed = !highest_only && count != Amount::Fixed(1);
            let assigns = matches!(then[0], Effect::Choice(ChoiceEffect::AssignPair { .. }));
            let outer = self.result;
            if summed && !assigns {
                self.result = Some("the total of those results");
            }
            let then_said = self.effect(&Effect::Sequence(then));
            self.result = outer;
            if assigns {
                text.push_str(" and ");
                text.push_str(&then_said.join(". "));
            } else {
                text.push_str(". ");
                // Whatever holds the instruction ends its last sentence.
                let then_said = super::abilities::sentences(&then_said);
                text.push_str(then_said.trim_end_matches('.'));
            }
        }
        if let Some(results) = table {
            text.push('.');
            if let Some(cast) = self.casts_up_to_x(results) {
                text.push(' ');
                text.push_str(&cast);
            } else {
                text.push_str(&self.result_rows(results));
            }
        }
        text
    }

    /// "Create a 3/3 colorless Robot artifact creature token. If you rolled 6 or higher, instead
    /// create that token and a Treasure token.", of a trigger on one die.
    pub(super) fn rolled_tokens_instead(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            Condition::RolledAtLeast(n),
            &Effect::CreateTokensTogether(player, &[(token, 1), (beside, count)]),
            Some(
                instruction @ &Effect::CreateTokens {
                    player: same_player,
                    token: same_token,
                    count: Amount::Fixed(1),
                    arrival: crate::Arrival::NONE,
                },
            ),
        ) = (condition, then, otherwise)
        else {
            return None;
        };
        if player != same_player || !std::ptr::eq(token, same_token) {
            return None;
        }
        let mut clauses = self.effect(instruction);
        let beside = self.tokens(beside, Amount::Fixed(count));
        clauses.push(format!(
            "if you rolled {n} or higher, instead create that token and {beside}"
        ));
        Some(clauses)
    }

    /// "You may reveal the top card of your library. Whenever you reveal a card with mana value
    /// less than the result this way, [reflexive ability]", of an ability that triggered on a die.
    pub(super) fn revealed_below_the_result(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            may @ Effect::May {
                effect: Effect::Reveal(_),
                ..
            },
            Effect::If {
                condition: Condition::Did,
                then:
                    &Effect::Reflexive {
                        condition:
                            Some(Condition::Compare(
                                Amount::ManaValue(Objects::Those),
                                Comparison::LessThan,
                                Amount::DieResult,
                            )),
                        ability,
                        carrying: None,
                        object: Some(&Objects::Those),
                    },
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(&may);
        let lead = "you reveal a card with mana value less than the result this way";
        let mut then = self.reflexive_led(lead, ability, false);
        if let Some(first) = then.first_mut()
            && let Some(rest) = first.strip_prefix("when ")
        {
            *first = format!("whenever {rest}");
        }
        clauses.extend(then);
        Some(clauses)
    }

    /// "Roll a dN. This deals damage to that player equal to the result." or
    /// "Roll a dN. This creature gets +X/+0 until end of turn, where X is the result minus M."
    pub(super) fn roll_die_followup(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [Effect::RollDie(roll), second, rest @ ..] = effects else {
            return None;
        };
        if !roll.results.is_empty() || roll.dice.is_some() {
            return None;
        }
        // "Roll a d20. When you do, put X +1/+1 counters on ..., where X is the result."
        if let Effect::Reflexive {
            condition: None,
            ability,
            carrying: Some(&Amount::ThatMany),
            object: None,
        } = *second
            && rest.is_empty()
        {
            let mut clauses = vec![self.roll_die(*roll)];
            self.x_is = Some("the result".to_owned());
            self.carried_x = true;
            clauses.extend(self.reflexive(None, ability));
            self.carried_x = false;
            return Some(clauses);
        }
        let followup = match *second {
            Effect::DealDamage {
                to,
                amount: Amount::ThatMany,
            } => {
                let to = self.recipients(to);
                format!("{} deals damage to {to} equal to the result", self.this)
            }
            Effect::Modify {
                objects,
                modifications:
                    &[
                        crate::Modification::ModifyPtBy {
                            power: &Amount::Difference(&Amount::ThatMany, &Amount::Fixed(n)),
                            toughness: &Amount::Fixed(0),
                            signs: crate::PtSigns::Plus,
                        },
                    ],
                duration: crate::Duration::EndOfTurn,
            } => format!(
                "{} gets +X/+0 until end of turn, where X is the result minus {n}",
                self.objects(objects)
            ),
            Effect::Scry {
                player,
                count: Amount::ThatMany,
            } => {
                let scry = self.clause(player, ("scry", "scries"), |_| "X".to_owned());
                format!("{scry}, where X is the result")
            }
            _ => return None,
        };
        let mut clauses = vec![self.roll_die(*roll), followup];
        if !rest.is_empty() {
            if let Some(tail) = self.attach_to_other_random_opponent(rest) {
                clauses.extend(tail);
            } else {
                for effect in rest {
                    clauses.extend(self.effect(effect));
                }
            }
        }
        Some(clauses)
    }
}

/// `cast`, "cast an instant or sorcery spell from your hand", with the spell's mana value limited
/// by a die `result`: "an instant or sorcery spell with mana value less than or equal to the other
/// result from your hand".
pub(super) fn spell_within(cast: &str, result: &str) -> String {
    let said = format!(" spell with mana value less than or equal to {result} from ");
    cast.replacen(" spell from ", &said, 1)
}
