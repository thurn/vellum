//! The change of a [`crate::Modification::ModifyPtBy`] after "gets": "+1/+1 for each artifact you
//! control", "-X/-X, where X is your life total", "-0/-X".

use super::super::Ctx;
use super::super::block_keywords::{beyond, for_each};
use super::super::filters::{Kind, zone_name};
use super::super::references::mentions_owner;
use super::super::words::{number, plural};
use crate::continuous::PtSigns;
use crate::effect::{Amount, Condition, Objects, PaidAmount, Players, Quality, Span, Tally};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// The change of a [`Modification::ModifyPtBy`] after "gets", each side signed as `signs`
    /// say: "+1/+1 for each artifact you control", "-X/-X", "+X/-X", or "-X/-X, where X is
    /// your life total".
    pub(in crate::render) fn pt_by(
        &mut self,
        power: Amount,
        toughness: Amount,
        signs: PtSigns,
    ) -> String {
        // "+1/+0 for each creature you control", "+0/+1 for each Gate you control". A
        // side that falls is said as "-X" instead.
        if !self.where_x
            && !signs.lowers_power()
            && !signs.lowers_toughness()
            && let Some((n, objects, raised_power)) = one_side_counted(power, toughness)
        {
            let each = self.one_of_counted(objects);
            let (power, toughness) = if raised_power { (n, 0) } else { (0, n) };
            return format!("+{power}/+{toughness} for each {each}");
        }
        if !self.where_x
            && !signs.lowers_power()
            && !signs.lowers_toughness()
            && let Some(said) = self.raised_for_each_on_stickers(power, toughness)
        {
            return said;
        }
        // "+1/+0 for each other Assassin you control and each Assassin card in your graveyard".
        if !self.where_x
            && !signs.lowers_power()
            && !signs.lowers_toughness()
            && let Amount::Sum(Amount::Count(a), Amount::Count(b)) = power
            && toughness == Amount::Fixed(0)
        {
            let first = self.one_of_counted(**a);
            let second = self.one_of_counted(**b);
            return format!("+1/+0 for each {first} and each {second}");
        }
        // "+1/+0 for each {B} or {R} spent this way".
        if !self.where_x
            && !signs.lowers_power()
            && !signs.lowers_toughness()
            && let Amount::Paid(PaidAmount::UpkeepManaSpent(colors)) = power
            && toughness == Amount::Fixed(0)
        {
            return format!(
                "+1/+0 for each {} spent this way",
                super::super::references::count_of::upkeep_color_symbols(colors)
            );
        }
        // "+1/+0 for each opponent you have".
        let opponents = Amount::PlayerCount(Players::EachOpponent);
        let side = |amount: Amount| match amount {
            Amount::Fixed(0) => Some(0),
            amount if amount == opponents => Some(1),
            _ => None,
        };
        if !self.where_x
            && !signs.lowers_power()
            && !signs.lowers_toughness()
            && (power == opponents || toughness == opponents)
            && let (Some(power), Some(toughness)) = (side(power), side(toughness))
        {
            return format!("+{power}/+{toughness} for each opponent you have");
        }
        if let Some(said) = self.lowered_within_toughness(power, toughness, signs) {
            return said;
        }
        let mut said = match self.per_basic_land_type(power, toughness) {
            Some(said) => said,
            None => self.raised_pt_by(power, toughness),
        };
        // The raised form starts "+[power]/+[toughness]"; a lowered side swaps its "+".
        if signs.lowers_power() && said.starts_with('+') {
            said.replace_range(0..1, "-");
        }
        if signs.lowers_toughness()
            && let Some(slash) = said.find("/+")
        {
            said.replace_range(slash + 1..slash + 2, "-");
        }
        said
    }

    /// "-X/-Y. If that creature is attacking, X is the number of snow lands defending player
    /// controls. Otherwise, X is the number of snow lands its controller controls. Y is equal to X
    /// or to enchanted creature's toughness minus 1, whichever is smaller", of a toughness lowered
    /// by the lesser of the two, said as X less what X is over the other.
    fn lowered_within_toughness(
        &mut self,
        power: Amount,
        toughness: Amount,
        signs: PtSigns,
    ) -> Option<String> {
        let Amount::If {
            condition: Condition::Is(Objects::AttachedTo, Filter::Attacking),
            then:
                Amount::Count(Objects::InZoneOf {
                    zone: Zone::Battlefield,
                    players: Players::DefendingPlayer,
                    filter: theirs,
                }),
            otherwise:
                Amount::Count(Objects::InZoneOf {
                    zone: Zone::Battlefield,
                    players: Players::ControllerOf(Objects::AttachedTo),
                    filter: controlled,
                }),
        } = power
        else {
            return None;
        };
        let Amount::Difference(
            x,
            Amount::Difference(
                also_x,
                Amount::Difference(Amount::Toughness(Objects::Those), Amount::Fixed(less)),
            ),
        ) = toughness
        else {
            return None;
        };
        if signs != PtSigns::Minus || *x != power || **also_x != power {
            return None;
        }
        let theirs = self.noun(*theirs, Kind::Permanent).plural(Kind::Permanent);
        let controlled = self
            .noun(*controlled, Kind::Permanent)
            .plural(Kind::Permanent);
        let host = self.objects(Objects::AttachedTo);
        Some(format!(
            "-X/-Y. If that creature is attacking, X is the number of {theirs} defending player \
             controls. Otherwise, X is the number of {controlled} its controller controls. Y is \
             equal to X or to {host}'s toughness minus {less}, whichever is smaller"
        ))
    }

    /// Domain's "+1/+1 for each basic land type among lands you control", or "+1/+0".
    fn per_basic_land_type(&mut self, power: Amount, toughness: Amount) -> Option<String> {
        let counted = if power == Amount::Fixed(0) {
            toughness
        } else {
            power
        };
        let Amount::Distinct(Quality::BasicLandType, objects) = counted else {
            return None;
        };
        let by = |side: Amount| match side {
            Amount::Fixed(0) => Some(0),
            side if side == counted => Some(1),
            _ => None,
        };
        let (power, toughness) = (by(power)?, by(toughness)?);
        if self.where_x {
            return None;
        }
        let among = self.tallied(*objects);
        Some(format!(
            "+{power}/+{toughness} for each basic land type among {among}"
        ))
    }

    /// The change of a [`Modification::ModifyPtBy`] that raises both: "+1/+1 for each artifact
    /// you control", "+1/+1 for each creature in your party", "+2/+2 for each Aura attached to
    /// it", "+X/+X", or "+X/+X, where X is [amount]".
    #[allow(clippy::too_many_lines, reason = "one template per shape of amount")]
    fn raised_pt_by(&mut self, power: Amount, toughness: Amount) -> String {
        // "Up to X target creatures get +X/+X until end of turn, where X is ...": the same X, which
        // the end of the ability says once.
        if let Some(x) = self.x_is.clone()
            && power == toughness
            && !matches!(power, Amount::Fixed(_))
            && x == self.amount(power)
        {
            return "+X/+X".to_owned();
        }
        let scaled_count = |amount: Amount| {
            let (n, amount) = if let Amount::Times(n, of) = amount {
                (n, *of)
            } else {
                (1, amount)
            };
            if let Amount::DividedBy {
                of: Amount::Count(objects),
                by,
            } = amount
            {
                Some((n, **objects, by))
            } else {
                None
            }
        };
        if let Some((n, objects, by)) = scaled_count(power)
            && let Some(toughness) = if power == toughness {
                Some(n)
            } else if let Amount::Fixed(0) = toughness {
                Some(0)
            } else {
                scaled_count(toughness).and_then(|(m, other, divisor)| {
                    (objects == other && by == divisor).then_some(m)
                })
            }
            && let Some(group) = self.counted_group(objects, by)
        {
            return format!("+{n}/+{toughness} for every {group}");
        }
        if self.where_x
            && let Some(said) = self.pt_named_x(power, toughness)
        {
            return said;
        }
        // "+1/+0 for each color among Allies you control".
        if let Amount::Distinct(Quality::Color, objects) = power
            && let Some(toughness) = if toughness == power {
                Some(1)
            } else if let Amount::Fixed(0) = toughness {
                Some(0)
            } else {
                None
            }
        {
            let among = self.counted_objects(*objects);
            return format!("+1/+{toughness} for each color among {among}");
        }
        // "+1/+0 for each of its colors", "+1/+1 for each of its colors" and "+2/+2 for each
        // of its colors".
        let (scale, counted) = match power {
            Amount::Times(n, of) => (n, *of),
            other => (1, other),
        };
        if let Amount::ColorsOf(objects) = counted
            && let Some(raised) = if toughness == power {
                Some(scale)
            } else if let Amount::Fixed(0) = toughness {
                Some(0)
            } else {
                None
            }
        {
            let whose = if objects == Objects::AttachedTo {
                "its".to_owned()
            } else {
                self.objects_possessive(objects)
            };
            return format!("+{scale}/+{raised} for each of {whose} colors");
        }
        // "+2/+0 for each graveyard with seven or more cards in it".
        if let Amount::PlayersWho(players, condition) = counted
            && let Some(raised) = if toughness == power {
                Some(scale)
            } else if let Amount::Fixed(0) = toughness {
                Some(0)
            } else {
                None
            }
        {
            let (one, _) = self.players_who(players, *condition);
            return format!("+{scale}/+{raised} for each {one}");
        }
        // "+1/+1 for each experience counter you have", "+1/+1 for each poison counter your
        // opponents have".
        if let Amount::PlayerCounters(players @ (Players::You | Players::EachOpponent), kind) =
            counted
            && let Some(raised) = if toughness == power {
                Some(scale)
            } else if let Amount::Fixed(0) = toughness {
                Some(0)
            } else {
                None
            }
        {
            let holders = if players == Players::You {
                "you have"
            } else {
                "your opponents have"
            };
            return format!(
                "+{scale}/+{raised} for each {} counter {holders}",
                kind.name()
            );
        }
        // "+1/+0 for each creature in your party".
        if let (Amount::Party(players), Amount::Fixed(0)) = (power, toughness) {
            let whose = self.possessive(players);
            return format!("+1/+0 for each creature in {whose} party");
        }
        // "+1/+1 for each point of bushido it has".
        if let (Amount::BushidoPoints(_), Amount::BushidoPoints(_)) = (power, toughness) {
            return "+1/+1 for each point of bushido it has".to_owned();
        }
        // "+1/+0 for each time it has attacked this turn".
        if let (Amount::AttacksThisTurn(objects), Amount::Fixed(0)) = (power, toughness) {
            let who = self.objects(objects);
            return format!("+1/+0 for each time {who} has attacked this turn");
        }
        // "+1/+0 for each card you've drawn this turn".
        if let (Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn), Amount::Fixed(0)) =
            (power, toughness)
        {
            return "+1/+0 for each card you've drawn this turn".to_owned();
        }
        if let Some(one_sided) = self.one_side_by(power, toughness) {
            return one_sided;
        }
        if let Some(each) = for_each(power, toughness) {
            let ((power, toughness), one) = (each.by, self.one_of_counted(each.objects));
            let beyond = match each.left_out {
                0 => String::new(),
                n => format!(" {}", beyond(n)),
            };
            return format!("+{power}/+{toughness} for each {one}{beyond}");
        }
        if power != toughness {
            // "Where X is the exiled creature card's power and Y is its toughness".
            let toughness = match (power, toughness) {
                (Amount::Power(of), Amount::Toughness(same)) if of == same => {
                    "its toughness".to_owned()
                }
                _ => self.amount(toughness),
            };
            return format!(
                "+X/+Y, where X is {} and Y is {toughness}",
                self.amount(power),
            );
        }
        // "-1/-1 for each modified creature you controlled as you cast this spell".
        if let Amount::AsCast(of) = power {
            let raised = self.raised_pt_by(*of, *of);
            let raised = raised.replacen(" you control", " you controlled", 1);
            return format!("{raised} as you cast this spell");
        }
        if let Amount::Count(objects) = power {
            return format!("+1/+1 for each {}", self.one_of_counted(*objects));
        }
        if let Amount::Sum(Amount::Count(a), Amount::Count(b)) = power {
            let first = self.one_of_counted(**a);
            return format!(
                "+1/+1 for each {first} and each {}",
                self.one_of_counted(**b)
            );
        }
        if power == Amount::Paid(PaidAmount::CountersPaid)
            && let Some(each) = self.for_each_removed()
        {
            return format!("+1/+1 {each}");
        }
        if let Amount::Counters(objects, kind) = power {
            // "+1/+1 for each +1/+1 counter on other creatures you control".
            if let Objects::ExceptThose(_) = objects {
                let others = self.counted_objects(objects);
                return format!("+1/+1 for each {} counter on {others}", kind.name());
            }
            if self.says_among() {
                let among = self.counted_objects(objects);
                return format!("+1/+1 for each {} counter among {among}", kind.name());
            }
            return format!(
                "+1/+1 for each {} counter on {}",
                kind.name(),
                self.objects(objects)
            );
        }
        // "Equipped creature gets +1/+1 for each counter on it."
        if let Amount::AllCounters(objects) = power {
            let on = if *objects == Objects::AttachedTo {
                "it".to_owned()
            } else {
                self.objects(*objects)
            };
            return format!("+1/+1 for each counter on {on}");
        }
        // "+1/+1 for each white mana symbol in its mana cost".
        if let Amount::ManaSymbols { objects, colors } = power {
            return format!("+1/+1 for each {}", self.one_mana_symbol(objects, colors));
        }
        if let Amount::CreatureTypesOf(objects) = power {
            let whose = self.objects_possessive(objects);
            return format!("+1/+1 for each of {whose} creature types");
        }
        if let Amount::NameStickers { on, metric } = power
            && power == toughness
        {
            return format!("+1/+1 for each {}", self.each_on_stickers(on, metric, true));
        }
        if let Amount::TypeWordCount(_) = power
            && power == toughness
        {
            return "+1/+1 for each supertype, card type, and subtype it has".to_owned();
        }
        if let Amount::AtMost(most, of) = power {
            let raised = self.raised_pt_by(*of, *of);
            return format!("{raised}, to a maximum of {most}");
        }
        if let Amount::Times(n, Amount::Count(objects)) = power {
            return format!("+{n}/+{n} for each {}", self.one_of_counted(**objects));
        }
        if let Amount::Party(players) = power {
            return format!(
                "+1/+1 for each creature in {} party",
                self.possessive(players)
            );
        }
        // "+1/+1 for each unspent green mana you have".
        if let Amount::UnspentManaOf(Players::You, color) = power {
            return format!(
                "+1/+1 for each unspent {} mana you have",
                crate::naming::mana_color(color)
            );
        }
        // "+2/+2 for each differently named dungeon you've completed".
        let (n, one) = match power {
            Amount::Times(n, of) => (n, *of),
            other => (1, other),
        };
        if let Amount::CompletedDungeonsDistinct(players) = one {
            let who = self.has_completed(players);
            return format!("+{n}/+{n} for each differently named dungeon {who}");
        }
        if one == Amount::PlayersLost {
            return format!("+{n}/+{n} for each player who has lost the game");
        }
        // "+1/+1 for each time you've cast your commander from the command zone this game".
        if let Amount::CommanderCasts(players) = one {
            let who = self.has_cast_commander(players);
            return format!("+{n}/+{n} for each time {who}");
        }
        if power == Amount::X || (self.carried_x && power == Amount::Carried) {
            return "+X/+X".to_owned();
        }
        format!("+X/+X, where X is {}", self.amount(power))
    }

    /// The raised form where one side is a number and the other an amount: "+X/+0, where X is
    /// [amount]" and "+0/+X".
    fn one_side_by(&mut self, power: Amount, toughness: Amount) -> Option<String> {
        if let Amount::Fixed(toughness) = toughness
            && !matches!(power, Amount::Fixed(_))
        {
            let pt = format!("+X/{toughness:+}");
            return Some(if power == Amount::X {
                pt
            } else {
                format!("{pt}, where X is {}", self.amount(power))
            });
        }
        // "-0/-X, where X is the number of artifacts you control".
        if let Amount::Fixed(power) = power
            && !matches!(toughness, Amount::Fixed(_))
        {
            let pt = format!("{power:+}/+X");
            return Some(if toughness == Amount::X {
                pt
            } else {
                format!("{pt}, where X is {}", self.amount(toughness))
            });
        }
        None
    }

    /// "+X/+X", "+X/+0" or "+0/+X", with what X is left for the end of the sentence.
    fn pt_named_x(&mut self, power: Amount, toughness: Amount) -> Option<String> {
        if power == toughness {
            return self.says_x(power).then(|| "+X/+X".to_owned());
        }
        if let Amount::Fixed(toughness) = toughness {
            return self.says_x(power).then(|| format!("+X/{toughness:+}"));
        }
        if let Amount::Fixed(power) = power {
            return self.says_x(toughness).then(|| format!("{power:+}/+X"));
        }
        None
    }

    /// A group of objects counted in one increment, such as "seven cards in your graveyard".
    fn counted_group(&mut self, objects: Objects, size: u8) -> Option<String> {
        if !matches!(objects, Objects::InZoneOf { .. } | Objects::All { .. }) {
            return None;
        }
        if size != 1 {
            return Some(format!(
                "{} {}",
                number(size),
                self.counted_objects(objects)
            ));
        }
        if let Objects::All { zone, filter } = objects
            && matches!(zone, Zone::Library | Zone::Hand | Zone::Graveyard)
            && !mentions_owner(filter)
        {
            return Some(format!(
                "one {} in all {}",
                self.one_of_counted(objects),
                plural(zone_name(zone))
            ));
        }
        Some(format!("one {}", self.one_of_counted(objects)))
    }

    /// "For each card discarded this way, creatures you control get +1/+0".
    pub(in crate::render::modify) fn discarded_this_way_pt(
        &mut self,
        objects: Objects,
        modifications: &[crate::continuous::Modification],
    ) -> Option<String> {
        let [
            crate::continuous::Modification::ModifyPtBy {
                power: Amount::DiscardedThisWayBy(players),
                toughness: Amount::Fixed(0),
                signs: PtSigns::Plus,
            },
        ] = modifications
        else {
            return None;
        };
        let who = self.modified_objects(objects);
        let plural = self.is_plural(objects);
        let get = if plural { "get" } else { "gets" };
        let discarded = if *players == Players::You {
            "discarded this way".to_owned()
        } else {
            format!("{} discarded this way", self.player(*players))
        };
        self.plural = plural;
        Some(format!("for each card {discarded}, {who} {get} +1/+0"))
    }

    /// A group gaining keywords and a bonus based on its own size names the group twice.
    pub(in crate::render::modify) fn keywords_and_own_size(
        &mut self,
        objects: Objects,
        modifications: &[crate::continuous::Modification],
    ) -> Option<String> {
        let [
            crate::continuous::Modification::AddKeywords(gained),
            crate::continuous::Modification::ModifyPtBy {
                power,
                toughness,
                signs: PtSigns::Plus,
            },
        ] = modifications
        else {
            return None;
        };
        if power == toughness
            && let Amount::Count(counted) = **power
            && objects == *counted
            && matches!(
                objects,
                Objects::All {
                    zone: Zone::Battlefield,
                    ..
                }
            )
        {
            let group = self.counted_objects(objects);
            let gained = super::super::words::list(&super::super::words::keywords(*gained), "and");
            self.plural = true;
            return Some(format!(
                "{group} gain {gained} and get +X/+X, where X is the number of {group}"
            ));
        }
        None
    }
}

/// When one of power and toughness counts objects and the other doesn't change: how much each
/// object adds, the objects, and whether it is power that rises.
fn one_side_counted(power: Amount, toughness: Amount) -> Option<(u8, Objects, bool)> {
    let (counted, raised_power) = if toughness == Amount::Fixed(0) {
        (power, true)
    } else if power == Amount::Fixed(0) {
        (toughness, false)
    } else {
        return None;
    };
    if let Amount::Count(objects) = counted {
        Some((1, *objects, raised_power))
    } else if let Amount::Times(n, &Amount::Count(objects)) = counted {
        Some((n, *objects, raised_power))
    } else {
        None
    }
}
