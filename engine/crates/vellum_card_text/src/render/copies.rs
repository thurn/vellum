//! The rules text of copying (a token copy of an object, and a copy of a spell), and of
//! changing the targets of a spell or ability.

use super::Ctx;
use super::filters::Kind;
use super::words::with_article;
use super::zone_moves::put_there;
use crate::continuous::Duration;
use crate::cost::CastingOption;
use crate::effect::{Amount, Arrival, CopyChange, CopyException, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::{ExceptIx, GrantIx};

mod conditional;
use conditional::given_supertypes;

/// What one of the forms a permanent may become as it enters is called where its controller
/// chooses one ([`crate::Rewrite::EntersAsForm`]): "3/3 with flying".
pub fn render_form(form: &CopyException) -> Option<String> {
    let (pt, with) = form_parts(form)?;
    Some(match with {
        Some(keywords) => format!("{pt} with {keywords}"),
        None => pt,
    })
}

/// The power and toughness of a form and the keywords it has, if any: "3/3" and "flying".
fn form_parts(form: &CopyException) -> Option<(String, Option<String>)> {
    let [CopyChange::PowerToughness(power, toughness), rest @ ..] = form.0 else {
        return None;
    };
    let keywords = match rest {
        [] => None,
        [CopyChange::AddKeywords(keywords)] => Some(super::words::list(
            &super::words::keywords(*keywords),
            "and",
        )),
        _ => return None,
    };
    Some((format!("{power}/{toughness}"), keywords))
}

impl Ctx {
    /// The clauses of creating copies. A target whose description ends in a clause of its own is
    /// chosen first, as Yenna, Redtooth Regent says: "Choose target enchantment you control that
    /// doesn't have the same name as another permanent you control. Create a token that's a copy
    /// of it".
    pub(super) fn create_copies(
        &mut self,
        player: Players,
        of: Objects,
        count: Amount,
        except: Option<ExceptIx>,
        arrival: Arrival,
    ) -> Vec<String> {
        let described = if let Objects::Target(n) = of {
            self.targets
                .get(n.index())
                .is_some_and(|spec| compares_with_another(spec.filter))
                && self.mentioned.get(n.index()) != Some(&true)
        } else {
            false
        };
        if described {
            let chosen = self.copied_object(of);
            let copy = self.copies_created(player, of, Some("it"), count, except, arrival);
            return vec![format!("choose {chosen}"), copy];
        }
        if self.flipped_until_loss && count == Amount::ThatMany {
            return self.copy_for_each_flip(player, of, except, arrival);
        }
        vec![self.copies_created(player, of, None, count, except, arrival)]
    }

    /// "[Player] creates a token that's a copy of [object]", or "a 1/1 token copy of ...", with
    /// `named` for an object the clause before has named.
    pub(super) fn copies_created(
        &mut self,
        player: Players,
        of: Objects,
        named: Option<&str>,
        count: Amount,
        except: Option<ExceptIx>,
        arrival: Arrival,
    ) -> String {
        let each = self.each_copied(of, count, arrival);
        let of_named = of;
        let created = self.clause(player, ("create", "creates"), |c| {
            let of = match (named, &each) {
                (Some(named), _) => named.to_owned(),
                (None, Some((_, copied))) => (*copied).to_owned(),
                (None, None) => c.copied_object(of),
            };
            let changes = except
                .and_then(|ix| c.face?.excepts.get(ix.index()))
                .map_or(&[][..], |exception| exception.0);
            // The power and toughness the last change sets (CR 707.9b): "The final set of
            // values for that characteristic becomes part of the copiable values".
            let pt = changes.iter().rev().find_map(|change| match *change {
                CopyChange::PowerToughness(p, t) => Some((p, t)),
                CopyChange::SourcePowerToughness
                | CopyChange::Colors(_)
                | CopyChange::AddColors(_)
                | CopyChange::AddSubtype(_)
                | CopyChange::AddCardTypes(_)
                | CopyChange::SetCardTypes(_)
                | CopyChange::Name(_)
                | CopyChange::WithoutSupertypes(_)
                | CopyChange::StartingLoyalty(_)
                | CopyChange::StartingLoyaltyOfSacrificed
                | CopyChange::WithSupertypes(_)
                | CopyChange::CreatureType(_)
                | CopyChange::Has(_)
                | CopyChange::WithoutManaCost
                | CopyChange::IfCreature { .. }
                | CopyChange::AddKeywords(_) => None,
            });
            let whole = c.whole_exception(changes, count);
            let pt = if whole.is_some() { None } else { pt };
            // Offspring makes "a 1/1 token copy" (CR 702.175a); another card's same copy is
            // "a token that's a copy of that creature, except it's 1/1".
            let offspring = c.face.is_some_and(|face| {
                (face.casting.iter()).any(|option| matches!(option, CastingOption::Offspring(_)))
            });
            let pt = pt.filter(|&pt| pt != (1, 1) || count != Amount::Fixed(1) || offspring);
            let mut text = match (pt, count) {
                (Some((p, t)), _) => {
                    format!("{} token copy of {of}", with_article(&format!("{p}/{t}")))
                }
                (None, Amount::Fixed(1)) => format!("a token that's a copy of {of}"),
                (None, count) => {
                    let tokens = c.count_of(count, "token", "tokens");
                    format!("{tokens} that are copies of {of}")
                }
            };
            let mut exceptions = changes
                .iter()
                .filter(|change| pt.is_none() || !matches!(change, CopyChange::PowerToughness(..)))
                .map(|&change| c.copy_change(change, count != Amount::Fixed(1)))
                .peekable();
            if let Some(whole) = whole {
                text.push_str(", except it's ");
                text.push_str(&whole);
            } else if exceptions.peek().is_some() {
                text.push_str(", except ");
                text.push_str(&exceptions.collect::<Vec<_>>().join(" and "));
            }
            // "A token that's a copy of another target attacking creature and that's tapped
            // and attacking", and "a tapped token that's a copy of ...".
            if copies_each_exiled(of_named) && arrival.attacking.is_some() {
                // "Create a tapped and attacking token that's a copy of it": "it" is a card.
                text = text.replacen("a token", "a tapped and attacking token", 1);
            } else if let Some(words) = c.arrival_words(arrival, count) {
                text.push_str(" and ");
                text.push_str(&words);
            } else if arrival.tapped {
                text = match text.strip_prefix("a token") {
                    Some(rest) => format!("a tapped token{rest}"),
                    None => text.replacen(" token", " tapped token", 1),
                };
            }
            if let Some(host) = arrival.attached_to {
                text.push_str(" attached to ");
                text.push_str(&c.copy_host(*host));
            }
            text
        });
        match each {
            Some((each, _)) => format!("for each {each}, {created}"),
            None => created,
        }
    }

    /// What an instruction makes a copy of each of, and what it calls the one copied: "for each of
    /// them, create a tapped token that's a copy of it" of the permanents that entered together,
    /// and "for each nontoken permanent attached to it, create a token that's a copy of that
    /// permanent", when the copies enter attached.
    fn each_copied(
        &mut self,
        of: Objects,
        count: Amount,
        arrival: Arrival,
    ) -> Option<(String, &'static str)> {
        if of == Objects::Carried && self.carries_entrants() {
            return Some(("of them".to_owned(), "it"));
        }
        // "For each other nonland permanent you control, create a token that's a copy of that
        // permanent": one copy of each of a group, all at once.
        if matches!(of, Objects::Other(_)) && count == Amount::Fixed(1) {
            let group = self.objects(of);
            let each = group.strip_prefix("each ")?;
            return Some((each.to_owned(), "that permanent"));
        }
        // "For each creature card you own in exile with a memory counter on it, create a tapped
        // and attacking token that's a copy of it."
        if copies_each_exiled(of)
            && let Objects::All { filter, .. } = of
        {
            let kind = Kind::Card(None);
            let card = self.noun(filter, kind).singular(kind);
            let each = match card.split_once(" you own") {
                Some((card, rest)) => format!("{card} you own in exile{rest}"),
                None => format!("{card} in exile"),
            };
            return Some((each, "it"));
        }
        arrival.attached_to?;
        let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = of
        else {
            return None;
        };
        let each = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
        Some((each, "that permanent"))
    }

    /// What the copies enter attached to, named in full because "it" would be the permanent
    /// copied: "that creature".
    fn copy_host(&mut self, host: Objects) -> String {
        match self.objects(host).as_str() {
            "it" => "that creature".to_owned(),
            named => named.to_owned(),
        }
    }

    /// The exceptions said as one description of the token, where they make one: "it's a 5/5
    /// black Demon", with power, toughness, colors and creature type in one.
    fn whole_exception(&mut self, changes: &[CopyChange], count: Amount) -> Option<String> {
        match changes {
            [
                CopyChange::WithoutSupertypes(set),
                CopyChange::StartingLoyalty(n),
            ] if *set == crate::Supertypes::LEGENDARY && count == Amount::Fixed(1) => {
                Some(format!("not legendary and its starting loyalty is {n}"))
            }
            // "Except it's a 0/2 Thopter artifact creature with flying in addition to its
            // other types".
            [
                CopyChange::PowerToughness(p, t),
                CopyChange::AddSubtype(subtype),
                CopyChange::AddCardTypes(types),
                CopyChange::AddKeywords(keywords),
            ] if count == Amount::Fixed(1) => {
                let types = super::words::a_types(*types);
                let types = types.split_once(' ').map_or("", |(_, types)| types);
                let what = with_article(&format!("{p}/{t} {} {types}", subtype.name()));
                let keywords = super::words::list(&super::words::keywords(*keywords), "and");
                Some(format!(
                    "{what} with {keywords} in addition to its other types"
                ))
            }
            // "Except it's a 3/3 Golem artifact creature in addition to its other types".
            [
                CopyChange::PowerToughness(p, t),
                CopyChange::AddSubtype(subtype),
                CopyChange::AddCardTypes(types),
            ] if count == Amount::Fixed(1) => {
                let types = super::words::a_types(*types);
                let types = types.split_once(' ').map_or("", |(_, types)| types);
                let what = with_article(&format!("{p}/{t} {} {types}", subtype.name()));
                Some(format!("{what} in addition to its other types"))
            }
            [
                CopyChange::PowerToughness(p, t),
                CopyChange::Colors(colors),
                CopyChange::CreatureType(subtype),
            ] if count == Amount::Fixed(1) => {
                let colors = super::words::color_words(colors.read(&self.words));
                Some(with_article(&format!(
                    "{p}/{t} {colors} {}",
                    subtype.name()
                )))
            }
            // "Except it's a Food artifact with "...," and it loses all other card types", with a
            // comma in place of the quoted sentence's period.
            [
                CopyChange::SetCardTypes(types),
                CopyChange::CreatureType(subtype),
                CopyChange::Has(ix),
            ] if count == Amount::Fixed(1) => {
                let types = super::words::types(*types).join(" ");
                let kind = with_article(&format!("{} {types}", subtype.name()));
                let this = std::mem::replace(&mut self.this, "this token".to_owned());
                let granted = self.granted(*ix).replace(".\"", ",\"");
                self.this = this;
                Some(format!(
                    "{kind} with {granted} and it loses all other card types"
                ))
            }
            // "Except it's a 1/1 red Balloon creature in addition to its other colors and
            // types", then what it has.
            [
                CopyChange::PowerToughness(p, t),
                CopyChange::AddColors(colors),
                CopyChange::AddSubtype(subtype),
                rest @ ..,
            ] if count == Amount::Fixed(1) => {
                let colors = super::words::color_words(colors.read(&self.words));
                let what = with_article(&format!("{p}/{t} {colors} {}", subtype.name()));
                let mut has = String::new();
                for &change in rest {
                    has.push_str(" and ");
                    has.push_str(&self.copy_change(change, false));
                }
                Some(format!(
                    "{what} creature in addition to its other colors and types{has}"
                ))
            }
            _ => None,
        }
    }

    /// How many copies: "", " twice", " 3 times", " X times" or " for each of [amount]".
    fn copy_times(&mut self, count: Amount) -> String {
        match count {
            Amount::Fixed(1) => String::new(),
            Amount::Fixed(2) => " twice".to_owned(),
            Amount::Fixed(n) => format!(" {n} times"),
            Amount::X => " X times".to_owned(),
            Amount::YourInstantsAndSorceriesCastBefore => {
                " for each other instant and sorcery spell you've cast before it this turn"
                    .to_owned()
            }
            other @ (Amount::ThatMany
            | Amount::CountersPaid
            | Amount::TotalPowerPaid
            | Amount::KeptOnTop
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::Count(_)
            | Amount::Times(..)
            | Amount::DividedBy { .. }
            | Amount::Half { .. }
            | Amount::Plus(..)
            | Amount::Difference(..)
            | Amount::Sum(..)
            | Amount::Greatest(..)
            | Amount::Distinct(..)
            | Amount::Party(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::Devoured(_)
            | Amount::TimesMutated(_)
            | Amount::Divided { .. }
            | Amount::PlayersAttacked
            | Amount::UnspentMana(_)
            | Amount::ExcessDamage(_)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::AbilitiesAmong(..)
            | Amount::UnlockedDoors(_)
            | Amount::ManaValue(_)
            | Amount::TotalToxic(_)
            | Amount::ColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::AtMost(..)
            | Amount::Counters(..)
            | Amount::AllCounters(_)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::PlayerCounters(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::PlayersWithMore(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::CompletedDungeonsDistinct(_)
            | Amount::PlayerCount(_)
            | Amount::NotedLifeTotal(_)
            | Amount::StartingLife(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::ModesChosen
            | Amount::ChosenNumber
            | Amount::TimesReplicated
            | Amount::TimesKicked
            | Amount::DamageTakenThisTurn(_)
            | Amount::AttacksThisTurn(_)
            | Amount::DamageDealtByThisToPlayerThisTurn(_)
            | Amount::AsCast(_)
            | Amount::CrewersThisTurn
            | Amount::ColorsSpent
            | Amount::ColorsSpentOf(_)
            | Amount::ActivationColorsSpent
            | Amount::ManaSpentFrom { .. }
            | Amount::ManaSpentFromType { .. }
            | Amount::SnowManaSpent
            | Amount::ManaSpentOnEntrants
            | Amount::WereAttached(_)
            | Amount::ColorSpent(..)
            | Amount::ManaSpent(_)) => format!(" for each of {}", self.amount(other)),
        }
    }

    /// "Copy [spells], except that the copy is red. You may choose new targets for the copy."
    pub(super) fn copy_spell(
        &mut self,
        spells: Objects,
        count: Amount,
        except: Option<ExceptIx>,
        new_targets: bool,
        controller: Players,
    ) -> Vec<String> {
        let times = self.copy_times(count);
        let changes = except
            .and_then(|ix| self.face?.excepts.get(ix.index()))
            .map_or(&[][..], |exception| exception.0);
        // The colors the last change that sets them sets (CR 707.9b).
        let colors = changes.iter().rev().find_map(|change| match *change {
            CopyChange::Colors(colors) => Some(colors.read(&self.words)),
            CopyChange::AddColors(_)
            | CopyChange::PowerToughness(..)
            | CopyChange::SourcePowerToughness
            | CopyChange::AddSubtype(_)
            | CopyChange::AddCardTypes(_)
            | CopyChange::SetCardTypes(_)
            | CopyChange::Name(_)
            | CopyChange::WithoutSupertypes(_)
            | CopyChange::StartingLoyalty(_)
            | CopyChange::StartingLoyaltyOfSacrificed
            | CopyChange::WithSupertypes(_)
            | CopyChange::CreatureType(_)
            | CopyChange::Has(_)
            | CopyChange::WithoutManaCost
            | CopyChange::IfCreature { .. }
            | CopyChange::AddKeywords(_) => None,
        });
        let without = changes
            .iter()
            .fold(crate::Supertypes::NONE, |all, change| match *change {
                CopyChange::WithoutSupertypes(set) => all.union(set),
                CopyChange::WithSupertypes(_)
                | CopyChange::StartingLoyalty(_)
                | CopyChange::StartingLoyaltyOfSacrificed
                | CopyChange::CreatureType(_)
                | CopyChange::PowerToughness(..)
                | CopyChange::SourcePowerToughness
                | CopyChange::Colors(_)
                | CopyChange::AddColors(_)
                | CopyChange::AddSubtype(_)
                | CopyChange::AddCardTypes(_)
                | CopyChange::SetCardTypes(_)
                | CopyChange::Name(_)
                | CopyChange::Has(_)
                | CopyChange::WithoutManaCost
                | CopyChange::IfCreature { .. }
                | CopyChange::AddKeywords(_) => all,
            });
        // "Copy any number of target ... spells. You may choose new targets for the copies."
        let single = count == Amount::Fixed(1)
            && !(matches!(spells, Objects::Target(_)) && self.is_plural(spells));
        let the_copy = if single { "the copy" } else { "the copies" };
        let mut except = colors.map_or(String::new(), |colors| {
            let words = super::words::colors(colors);
            format!(
                ", except that {the_copy} is {}",
                super::words::list(&words, "and")
            )
        });
        if without.contains(crate::Supertypes::LEGENDARY) {
            except.push_str(", except ");
            except.push_str(if single { "it" } else { "they" });
            except.push_str(" isn't legendary if the spell is legendary");
        }
        for &change in changes {
            if matches!(
                change,
                CopyChange::AddKeywords(_) | CopyChange::WithSupertypes(_)
            ) {
                except.push_str(", except ");
                except.push_str(&self.copy_change(change, !single));
            }
        }
        let rest = format!("{times}{except}");
        // Demonstrate's "That player copies the spell": another player puts the copy on the
        // stack and chooses its targets.
        let copy = if controller == Players::You {
            self.acts(("copy", "copies"), spells, &rest)
        } else {
            self.clause(controller, ("copy", "copies"), |c| {
                format!("{}{rest}", c.moved(spells))
            })
        };
        let mut clauses = vec![copy];
        let inline = self.trigger.is_some_and(|t| t.this_turn) && self.records_and_or_nothing(0);
        if new_targets && controller == Players::You && inline {
            use std::fmt::Write as _;
            let _ = write!(clauses[0], " and you may choose new targets for {the_copy}");
        } else if new_targets && controller == Players::You {
            clauses.push(format!("you may choose new targets for {the_copy}"));
        } else if new_targets {
            clauses.push(format!("they may choose new targets for {the_copy}"));
        }
        clauses
    }

    /// One change a copy exception makes, as "except" says it: "it's 7/7", "it's an Illusion
    /// in addition to its other types", "it has \"...\"" (CR 707.9).
    pub(super) fn copy_change(&mut self, change: CopyChange, plural: bool) -> String {
        let is = if plural { "they're" } else { "it's" };
        let has = if plural { "they have" } else { "it has" };
        let possessive = if plural { "their" } else { "its" };
        match change {
            CopyChange::PowerToughness(p, t) => format!("{is} {p}/{t}"),
            CopyChange::SourcePowerToughness => format!(
                "{possessive} power and toughness are equal to {}'s power and toughness",
                self.this
            ),
            CopyChange::AddSubtype(subtype) => format!(
                "{is} {} in addition to {possessive} other types",
                with_article(subtype.name())
            ),
            CopyChange::AddCardTypes(types) => {
                let types = if plural {
                    super::words::plural_types(types)
                } else {
                    super::words::a_types(types)
                };
                format!("{is} {types} in addition to {possessive} other types")
            }
            CopyChange::SetCardTypes(types) => {
                let types = if plural {
                    super::words::plural_types(types)
                } else {
                    super::words::a_types(types)
                };
                let lose = if plural { "they lose" } else { "it loses" };
                format!("{is} {types} and {lose} all other card types")
            }
            CopyChange::CreatureType(subtype) => {
                format!("{is} {}", with_article(subtype.name()))
            }
            CopyChange::Name(name) => format!("{possessive} name is {name}"),
            CopyChange::WithoutSupertypes(_) => if plural {
                "they aren't legendary"
            } else {
                "it isn't legendary"
            }
            .to_owned(),
            CopyChange::WithSupertypes(set) => given_supertypes(set, is, possessive),
            CopyChange::IfCreature {
                except,
                counter,
                count,
            } => self.creature_exception(except, counter, count),
            CopyChange::Colors(colors) => {
                let words = super::words::colors(colors.read(&self.words));
                format!("{is} {}", super::words::list(&words, "and"))
            }
            CopyChange::AddColors(colors) => {
                let words = super::words::colors(colors.read(&self.words));
                format!(
                    "{is} {} in addition to {possessive} other colors",
                    super::words::list(&words, "and")
                )
            }
            CopyChange::AddKeywords(keywords) => format!(
                "{has} {}",
                super::words::list(&super::words::keywords(keywords), "and")
            ),
            CopyChange::WithoutManaCost => format!("{has} no mana cost"),
            CopyChange::StartingLoyalty(n) => format!("{possessive} starting loyalty is {n}"),
            CopyChange::StartingLoyaltyOfSacrificed => format!("{has} starting loyalty X"),
            CopyChange::Has(ix) if self.is_this_ability(ix) => format!("{has} this ability"),
            CopyChange::Has(ix) => format!("{has} {}", self.granted(ix)),
        }
    }

    /// Whether the ability at `ix` of the face's grants is the ability being written, as
    /// Thespian's Stage's copy keeps the ability that made it one: "except it has this
    /// ability". Abilities are data with no identity, so the two are compared by what they
    /// say.
    fn is_this_ability(&self, ix: GrantIx) -> bool {
        let granted = self.face.and_then(|face| face.grants.get(ix.index()));
        match (granted, self.ability) {
            (Some(granted), Some(this)) => format!("{granted:?}") == format!("{this:?}"),
            _ => false,
        }
    }

    /// "[Objects] become a copy of [of][duration][, except ...]" (CR 707.2, CR 707.9).
    pub(super) fn become_copy(
        &mut self,
        objects: Objects,
        of: Objects,
        except: Option<ExceptIx>,
        duration: crate::continuous::Duration,
    ) -> String {
        let plural = self.is_plural(objects);
        let subject = self.objects(objects);
        // "This becomes a copy of target creature card exiled with it".
        let saved_it = self.this_is_it;
        self.this_is_it |= objects == Objects::This;
        let of = self.objects(of);
        self.this_is_it = saved_it;
        let changes = except
            .and_then(|ix| self.face?.excepts.get(ix.index()))
            .map_or(&[][..], |exception| exception.0);
        let excepted: Vec<String> = changes
            .iter()
            .map(|&c| self.copy_change(c, plural))
            .collect();
        let except = if excepted.is_empty() {
            String::new()
        } else {
            format!(", except {}", excepted.join(" and "))
        };
        let duration = super::words::duration_suffix(duration, &self.this);
        let verb = if plural { "become" } else { "becomes" };
        self.plural = plural;
        // A long exception comes after what it excepts, so a long duration leads: "Until your
        // next turn, Volrath becomes a copy of target creature, except ...".
        if !except.is_empty() && duration == " until your next turn" {
            let lead = duration.trim_start();
            return format!("{lead}, {subject} {verb} a copy of {of}{except}");
        }
        format!("{subject} {verb} a copy of {of}{duration}{except}")
    }

    /// What a copy exception says of one permanent, each change a clause, except that a power
    /// and toughness and the subtypes right after it are one: "its name is Superior Spider-Man",
    /// "it's a 4/4 Spider Human Hero in addition to its other types".
    pub(super) fn copy_changes(&mut self, changes: &[CopyChange]) -> Vec<String> {
        let mut clauses = Vec::new();
        let mut rest = changes;
        while let [first, after @ ..] = rest {
            // "It's a Shapeshifter Rogue in addition to its other types": one clause.
            if let CopyChange::AddSubtype(one) = *first {
                let mut names = vec![one.name()];
                while let [CopyChange::AddSubtype(next), ..] = &rest[names.len()..] {
                    names.push(next.name());
                }
                if names.len() > 1 {
                    let what = with_article(&names.join(" "));
                    clauses.push(format!("it's {what} in addition to its other types"));
                    rest = &rest[names.len()..];
                    continue;
                }
            }
            let subtypes: Vec<&str> = after
                .iter()
                .map_while(|change| match *change {
                    CopyChange::AddSubtype(subtype) => Some(subtype.name()),
                    CopyChange::PowerToughness(..)
                    | CopyChange::SourcePowerToughness
                    | CopyChange::AddCardTypes(_)
                    | CopyChange::SetCardTypes(_)
                    | CopyChange::Colors(_)
                    | CopyChange::AddColors(_)
                    | CopyChange::Name(_)
                    | CopyChange::WithoutSupertypes(_)
                    | CopyChange::StartingLoyalty(_)
                    | CopyChange::StartingLoyaltyOfSacrificed
                    | CopyChange::WithSupertypes(_)
                    | CopyChange::CreatureType(_)
                    | CopyChange::Has(_)
                    | CopyChange::WithoutManaCost
                    | CopyChange::IfCreature { .. }
                    | CopyChange::AddKeywords(_) => None,
                })
                .collect();
            if let CopyChange::PowerToughness(p, t) = *first
                && !subtypes.is_empty()
            {
                let what = with_article(&format!("{p}/{t} {}", subtypes.join(" ")));
                clauses.push(format!("it's {what} in addition to its other types"));
                rest = &after[subtypes.len()..];
            } else {
                clauses.push(self.copy_change(*first, false));
                rest = after;
            }
        }
        clauses
    }

    /// "You may have this creature enter as a copy of any creature on the battlefield,
    /// except ...", or "of any creature card in a graveyard, except ..." (CR 707.9). With a
    /// duration, "as this artifact enters, you may have it become a copy of any creature on the
    /// battlefield until end of turn, except ...".
    pub(super) fn enter_as_copy(
        &mut self,
        of: Filter,
        zone: Zone,
        tapped: bool,
        except: Option<ExceptIx>,
        duration: Duration,
    ) -> String {
        let this = self.this.clone();
        let (kind, place) = if zone == Zone::Graveyard {
            let card = if of.says_put_there() {
                Kind::Card(Some(zone))
            } else {
                Kind::Card(None)
            };
            (card, "in a graveyard")
        } else {
            (Kind::Permanent, "on the battlefield")
        };
        let mut noun = self.noun(of, kind);
        let plain = noun.singular(kind);
        // "A creature you control" and "any permanent that entered this turn" already say
        // where the permanent is.
        let what = if plain.contains(" control") {
            with_article(&plain)
        } else if plain.contains(" entered ") {
            format!("any {plain}")
        } else {
            noun.before_with(place.to_owned());
            let put_there =
                put_there(of, false).map_or_else(String::new, |said| format!(" {said}"));
            format!("any {}{put_there}", noun.singular(kind))
        };
        let how = if tapped { " tapped" } else { "" };
        let clause = if duration == Duration::Indefinite {
            format!("you may have {this} enter{how} as a copy of {what}")
        } else {
            let until = super::words::duration_suffix(duration, &this);
            format!("as {this} enters, you may have it become a copy of {what}{until}")
        };
        let changes = except
            .and_then(|ix| self.face?.excepts.get(ix.index()))
            .map_or(&[][..], |exception| exception.0);
        let excepted = self.copy_changes(changes);
        if excepted.is_empty() {
            clause
        } else {
            // A second exception about the copy's size is set off by a comma, as Oracle sets it.
            // And a condition on one is set off after the "and": "and, if it's a creature, ...".
            let excepted = (excepted.join(" and "))
                .replace(
                    " and its power and toughness",
                    ", and its power and toughness",
                )
                .replace(" and if it's a creature", " and, if it's a creature");
            format!("{clause}, except {excepted}")
        }
    }

    /// "Casualty X. The copy isn't legendary and has starting loyalty X."
    /// ([`CastingOption::CasualtyX`]).
    pub(super) fn casualty_x_line(&mut self, except: ExceptIx) -> String {
        let changes = (self.face)
            .and_then(|face| face.excepts.get(except.index()))
            .map_or(&[][..], |exception| exception.0);
        let said: Vec<String> = (changes.iter())
            .map(|&change| {
                let said = self.copy_change(change, false);
                match said.strip_prefix("it ") {
                    Some(rest) => rest.to_owned(),
                    None => said.replacen("it's", "is", 1),
                }
            })
            .collect();
        format!("Casualty X. The copy {}.", said.join(" and "))
    }

    /// "[Copy], except it enters with a shield counter on it if you control that creature"
    /// ([`crate::Rewrite::EnterAsCopyWithCounter`]).
    pub(super) fn copy_with_counter(
        &mut self,
        copy: &str,
        of: Filter,
        counter: crate::CounterKind,
        if_copied: Filter,
    ) -> String {
        let kind = Kind::Permanent;
        let that = format!("that {}", self.noun(of, kind).singular(kind));
        let holds = if if_copied == Filter::Whose(&Players::You) {
            format!("you control {that}")
        } else if let Filter::Whose(players) = if_copied {
            self.clause(*players, ("control", "controls"), |_| that)
        } else {
            let what = self.noun(if_copied, kind).indefinite(kind);
            format!("{that} is {what}")
        };
        let counter = with_article(&format!("{} counter", counter.name()));
        format!("{copy}, except it enters with {counter} on it if {holds}")
    }

    /// "As this creature enters, it becomes your choice of a 3/3 creature with flying, a 2/5
    /// creature with vigilance, or a 0/12 creature with defender" (see CR 707.2).
    pub(super) fn enters_as_form(&mut self, forms: &[ExceptIx]) -> String {
        let forms: Vec<String> = forms
            .iter()
            .filter_map(|&ix| {
                let (pt, with) = form_parts(self.face?.excepts.get(ix.index())?)?;
                let with = with.map_or_else(String::new, |keywords| format!(" with {keywords}"));
                Some(with_article(&format!("{pt} creature{with}")))
            })
            .collect();
        format!(
            "as {} enters, it becomes your choice of {}",
            self.this,
            super::words::list(&forms, "or")
        )
    }

    /// "Change the target of target spell with a single target", "you may choose new targets
    /// for target spell", "change a target of target spell or ability to this creature".
    pub(super) fn change_targets(&mut self, of: Objects, how: crate::TargetChange) -> String {
        match how {
            crate::TargetChange::ChangeTheTarget => {
                self.clause(Players::You, ("change", "changes"), |c| {
                    format!("the target of {}", c.objects(of))
                })
            }
            crate::TargetChange::ChooseNew => {
                format!("you may choose new targets for {}", self.objects(of))
            }
            crate::TargetChange::ReselectAtRandomExcluding(excluding) => {
                let of = self.objects(of);
                let excluded = self.excluded_targets(*excluding);
                format!(
                    "reselect the targets of {of} at random. The new targets can't be {excluded}"
                )
            }
            // The ability has asked whether the spell has a single target.
            crate::TargetChange::ChangeOneTo(to)
                if (self.ability.and_then(|ability| ability.condition()))
                    == Some(&crate::Condition::HasSingleTarget(of)) =>
            {
                self.clause(Players::You, ("change", "changes"), |c| {
                    format!("the target to {} if able", c.objects(to))
                })
            }
            crate::TargetChange::ChangeOneTo(to) => {
                self.clause(Players::You, ("change", "changes"), |c| {
                    let of = c.objects(of);
                    format!("a target of {of} to {}", c.objects(to))
                })
            }
        }
    }
}

/// Whether a target's filter compares its name with other permanents'
/// ([`Filter::SharesNameWithAnother`]), which the text says in a clause after the noun.
fn compares_with_another(filter: Filter) -> bool {
    if let Filter::Not(inner) = filter {
        return compares_with_another(*inner);
    }
    if let Filter::All(parts) = filter {
        return parts.iter().any(|&part| compares_with_another(part));
    }
    matches!(
        filter,
        Filter::SharesNameWithAnother(_)
            | Filter::SharesCreatureTypeWith(_)
            | Filter::SharesColorWith(_)
            | Filter::SharesLandTypeWith(_)
    )
}

/// Whether the copies are of each card in exile that a filter accepts.
pub(super) const fn copies_each_exiled(of: Objects) -> bool {
    matches!(
        of,
        Objects::All {
            zone: Zone::Exile,
            ..
        }
    )
}
