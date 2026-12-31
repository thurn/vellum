//! Clauses written from a choice of any number of objects ([`Effect::ChooseCards`] with a
//! [`PickLimit`])
//! and what is done with them: "you may sacrifice any number of other creatures", "you may attach
//! any number of Equipment you control to target creature you control" and "you may remove a lore
//! counter from each of any number of Sagas you control".

use super::super::filters::Kind;
use super::super::zones::returned::could_attach;
use super::super::{Ctx, words};
use crate::effect::{
    Amount, Condition, Effect, FaceDownEffect, KeywordEffect, Objects, PickLimit, Players,
};
use crate::{ChosenKind, Duration, Filter, Join, Modification, Subtype, Words, Zone};

/// What an ability's choice of any number of objects ([`Effect::ChooseCards`] with
/// [`PickLimit::UpTo`]) picks
/// among, for its prompt: "other creatures", "Equipment", "Sagas". The player who controls them is
/// left out, since the prompt offers no others. `None` for an ability with no such choice.
pub fn render_any_number(ability: &crate::Ability, words: &crate::Words) -> Option<String> {
    let among = ability.any_number_of()?;
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(ability.kind())
    };
    Some(ctx.several(among, true))
}

impl Ctx {
    /// The choice of any number of objects and the instruction that acts on them, as one clause.
    /// Choosing none is declining, so Oracle text says "you may".
    pub(super) fn any_number_and(&mut self, choose: &Effect, act: &Effect) -> Option<String> {
        self.any_number_of(choose, act, true)
    }

    /// [`Ctx::any_number_and`], where `may` says whether the text says "you may".
    fn any_number_of(&mut self, choose: &Effect, act: &Effect, may: bool) -> Option<String> {
        let Effect::ChooseCards {
            player,
            among,
            count: Amount::Fixed(u8::MAX),
            limit: PickLimit::UpTo,
            ..
        } = *choose
        else {
            return None;
        };
        // "Exile any number of face-up creatures you control with disguise in a face-down pile,
        // shuffle that pile, then cloak them." It says no "may", as "tap any number" says none.
        if let Effect::Keyword(KeywordEffect::FaceDown(FaceDownEffect::CloakShuffled(
            Objects::Those,
        ))) = *act
        {
            let said = self.several(among, false);
            self.plural = true;
            return Some(format!(
                "exile any number of {said} in a face-down pile, shuffle that pile, then cloak \
                 them"
            ));
        }
        #[allow(
            clippy::wildcard_enum_match_arm,
            reason = "every other instruction stands alone"
        )]
        let (verb, before, after): (_, String, String) = match *act {
            Effect::Sacrifice(Objects::Those) => {
                (("sacrifice", "sacrifices"), String::new(), String::new())
            }
            // "Return any number of creatures that saddled it this turn to their owner's hand."
            Effect::ReturnToHand(Objects::Those) => (
                ("return", "returns"),
                String::new(),
                " to their owner's hand".to_owned(),
            ),
            Effect::Attach {
                objects: Objects::Those,
                to,
            } => {
                let host = self.attach_host(to);
                (("attach", "attaches"), String::new(), format!(" to {host}"))
            }
            Effect::RemoveCounters {
                objects: Objects::Those,
                kind: Some(kind),
                count,
                up_to: false,
            } => {
                let name = kind.name();
                let counters = self.count_of(
                    count,
                    &format!("{name} counter"),
                    &format!("{name} counters"),
                );
                (
                    ("remove", "removes"),
                    format!("{counters} from each of "),
                    String::new(),
                )
            }
            _ => return None,
        };
        // A player sacrifices only what they control (see CR 701.21a), which goes unsaid.
        let unsaid = matches!(act, Effect::Sacrifice(_));
        // Auras that couldn't go on the host aren't offered, which the card leaves to the rules.
        let attachable = matches!(
            *act,
            Effect::Attach { to, .. } if could_attach(among, to) || auras_and_equipment(among)
        );
        // A list of kinds is "artifacts, enchantments, and/or tokens", with no "may".
        let listed = (!attachable).then(|| self.kinds_listed(among)).flatten();
        self.may = may && listed.is_none();
        self.plural = true;
        Some(self.clause(player, verb, |c| {
            let said = if attachable {
                "Auras and Equipment you control".to_owned()
            } else {
                listed.unwrap_or_else(|| c.several(among, unsaid))
            };
            // "Any number of Auras", never "any number of all Auras".
            let said = said.strip_prefix("all ").unwrap_or(&said);
            format!("{before}any number of {said}{after}")
        }))
    }

    /// Each of several kinds you control in the plural, joined by "and/or": what "any number
    /// of" takes when the permanents may be of any of them.
    fn kinds_listed(&mut self, among: Objects) -> Option<String> {
        let Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All([Filter::AnyOf(kinds), Filter::Whose(Players::You)]),
        } = among
        else {
            return None;
        };
        let each: Vec<String> = (kinds.iter())
            .map(|&kind| self.noun(kind, Kind::Permanent).plural(Kind::Permanent))
            .collect();
        Some(words::list(&each, "and/or"))
    }

    /// "Sacrifice any number of artifacts, enchantments, and/or tokens, then draw that many
    /// cards", and "... Return that many creature cards from your graveyard to the
    /// battlefield."
    pub(super) fn any_number_sacrificed_then_matched(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            choose @ Effect::ChooseCards { among, .. },
            sacrifice @ Effect::Sacrifice(Objects::Those),
            rest @ ..,
        ] = effects
        else {
            return None;
        };
        // "Sacrifice any number of other permanents, then draw that many cards" says no
        // "may" either.
        if !matches!(
            *among,
            Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                ..
            })
        ) {
            self.kinds_listed(*among)?;
        }
        match *rest {
            [
                draw @ Effect::Draw {
                    player: Players::You,
                    count: Amount::ThatMany,
                },
            ] => {
                let first = self.any_number_of(choose, sacrifice, false)?;
                self.may = false;
                let drawn = self.effect(&draw).join(" ");
                Some(vec![format!("{first}, then {drawn}")])
            }
            [
                Effect::ChooseCards {
                    player: Players::You,
                    among:
                        Objects::InZoneOf {
                            zone: Zone::Graveyard,
                            players: &Players::You,
                            filter,
                        },
                    count: Amount::ThatMany,
                    limit: PickLimit::Exactly,
                    ..
                },
                Effect::ReturnToBattlefield(Objects::Those),
            ] => {
                let first = self.any_number_of(choose, sacrifice, false)?;
                let kind = Kind::Card(None);
                let cards = self.noun(filter, kind).plural(kind);
                self.plural = true;
                Some(vec![
                    first,
                    format!("return that many {cards} from your graveyard to the battlefield"),
                ])
            }
            _ => None,
        }
    }

    /// "You may exile one or more creature cards from your graveyard. When you do, ..., where
    /// X is the number of cards exiled this way": the reflexive ability counts what was exiled,
    /// and exiling none makes it do nothing.
    pub(super) fn any_number_exiled_then_reflexive(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            Effect::ChooseCards {
                player: Players::You,
                among:
                    Objects::All {
                        zone: Zone::Graveyard,
                        filter: Filter::All(&[kinds, Filter::Whose(&Players::You)]),
                    },
                count: Amount::Fixed(u8::MAX),
                limit: PickLimit::UpTo,
                ..
            },
            Effect::Exile(Objects::Those),
            reflexive @ Effect::Reflexive {
                carrying: Some(&Amount::Count(&Objects::Those)),
                ..
            },
        ] = effects
        else {
            return None;
        };
        let kind = Kind::Card(None);
        let cards = self.noun(kinds, kind).plural(kind);
        self.plural = true;
        let mut clauses = vec![format!(
            "you may exile one or more {cards} from your graveyard"
        )];
        for clause in self.effect(&reflexive) {
            clauses.push(clause.replace("that amount", "the number of cards exiled this way"));
        }
        Some(clauses)
    }

    /// "Sacrifice any number of creatures. Search your library and/or graveyard for a
    /// creature card with mana value less than or equal to the number of creatures sacrificed
    /// this way": the search counts the sacrifice, so the text offers no "may".
    pub(super) fn any_number_sacrificed_then_sought(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            choose @ Effect::ChooseCards { among, .. },
            sacrifice @ Effect::Sacrifice(Objects::Those),
            search @ (Effect::SearchZones { .. }
            | Effect::If {
                condition: Condition::Did,
                then:
                    Effect::Search {
                        count: Amount::ThatMany,
                        ..
                    },
                otherwise: Some(Effect::Shuffle { .. }),
            }),
        ] = effects
        else {
            return None;
        };
        let first = self.any_number_of(choose, sacrifice, false)?;
        // A search for "up to that many" names the count itself.
        if matches!(search, Effect::SearchZones { .. }) {
            let sacrificed = self.several(*among, true);
            self.paid_this_way = Some(format!("the number of {sacrificed} sacrificed this way"));
        } else {
            self.may = false;
        }
        let mut clauses = vec![first];
        // The shuffle for a sacrifice of nothing is part of the search the text names.
        let search = match search {
            Effect::If { then, .. } => *then,
            other => other,
        };
        clauses.extend(self.effect(search));
        Some(clauses)
    }

    /// "Return any number of Mountains you control to their owner's hand. ~ deals damage ...
    /// equal to twice the number of Mountains returned this way" and "sacrifice any number of
    /// lands, then add that much {C}": an instruction that follows either way counts the
    /// permanents, so the text offers no "may".
    pub(super) fn any_number_moved_then_counted(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [Effect::Sequence(moved), rest @ ..] = effects else {
            return None;
        };
        let [
            choose @ Effect::ChooseCards { among, .. },
            act @ (Effect::Sacrifice(Objects::Those) | Effect::ReturnToHand(Objects::Those)),
        ] = moved
        else {
            return None;
        };
        let Objects::InZoneOf {
            zone: Zone::Battlefield,
            players: &Players::You,
            filter,
        } = *among
        else {
            return None;
        };
        // "If you do, draw that many cards" leaves the choice a "may".
        if rest.is_empty() || rest.iter().any(|e| matches!(e, Effect::If { .. })) {
            return None;
        }
        let mut clauses = vec![self.any_number_of(choose, act, false)?];
        self.may = false;
        let noun = self.noun(filter, Kind::Permanent);
        let returned = matches!(act, Effect::ReturnToHand(_));
        for effect in rest {
            for clause in self.effect(effect) {
                clauses.push(if returned {
                    // "Discards a card for each Swamp returned this way".
                    let one = noun.singular(Kind::Permanent);
                    let several = noun.plural(Kind::Permanent);
                    clause
                        .replace(
                            "that many cards",
                            &format!("a card for each {one} returned this way"),
                        )
                        .replace(
                            "that many",
                            &format!("the number of {several} returned this way"),
                        )
                } else {
                    clause.replace("an amount of {C} equal to that many", "that much {C}")
                });
            }
        }
        // "Sacrifice any number of lands, then add that much {C}."
        if let [first, second] = clauses.as_slice()
            && self.next_join() == Some(Join::Then)
        {
            return Some(vec![format!("{first}, then {second}")]);
        }
        Some(clauses)
    }

    /// "Sacrifice any number of other creatures, then exile the top X cards of your library,
    /// where X is their total power": choosing none is a choice of its own, so the text offers
    /// no "may" before an instruction that follows either way.
    pub(super) fn any_number_sacrificed_then_exiled(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            choose @ Effect::ChooseCards { .. },
            sacrifice @ Effect::Sacrifice(Objects::Those),
            exile @ Effect::Exile(Objects::LibraryTop {
                count: Amount::Power(Objects::Sacrificed),
                ..
            }),
            rest @ ..,
        ] = effects
        else {
            return None;
        };
        let mut clauses = vec![self.any_number_of(choose, sacrifice, false)?];
        self.may = false;
        self.plural = true;
        clauses.extend(self.effect(exile));
        for effect in rest {
            clauses.extend(self.effect(effect));
        }
        Some(clauses)
    }

    /// "Discard any number of cards, then investigate twice for each card discarded this
    /// way."
    pub(super) fn discard_any_number_then_investigate(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            Effect::DiscardUpTo {
                player: Players::You,
                count: Amount::Fixed(u8::MAX),
            },
            Effect::Keyword(&KeywordEffect::InvestigateTimes {
                player: Players::You,
                times: &Amount::Times(n, &Amount::ThatMany),
                ..
            }),
        ] = effects
        else {
            return None;
        };
        let times = match n {
            1 => "once".to_owned(),
            2 => "twice".to_owned(),
            n => format!("{} times", words::number(n)),
        };
        self.discarded = Some(true);
        self.those_named = None;
        self.plural = true;
        Some(vec![format!(
            "discard any number of cards, then investigate {times} for each card discarded \
             this way"
        )])
    }

    /// "Reveal a card from your hand or the top card of your library. If you reveal a
    /// creature card this way, put it onto the battlefield."
    pub(super) fn reveal_from_hand_or_top(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Choose {
                player: Players::You,
                among:
                    Objects::And(
                        &Objects::InZoneOf {
                            zone: Zone::Hand,
                            players: &Players::You,
                            filter: Filter::Any,
                        },
                        &Objects::LibraryTop {
                            players: &Players::You,
                            count: Amount::Fixed(1),
                        },
                    ),
                ..
            },
            Effect::Reveal(Objects::Those),
            Effect::If {
                condition: Condition::Is(Objects::Those, filter),
                then: &Effect::PutOntoBattlefield(onto),
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        if onto.objects != Objects::Those {
            return None;
        }
        let kind = super::super::filters::Kind::Card(None);
        let card = self.noun(filter, kind).indefinite(kind);
        Some(vec![
            "reveal a card from your hand or the top card of your library".to_owned(),
            format!("if you reveal {card} this way, put it onto the battlefield"),
        ])
    }

    /// "Tap any number of untapped creatures you control. This creature gets +1/+1 until end
    /// of turn for each creature tapped this way." The text offers no "may": the choice of
    /// any number already allows none.
    pub(super) fn any_number_tapped(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        static EACH: Modification = Modification::plus_pt_by(&Amount::ThatMany, &Amount::ThatMany);
        // "You gain 4 life for each creature tapped this way."
        let mut life = None;
        // "Then tap any number of creatures you control", with nothing said of how many, is
        // chosen among any permanents, untapped or not.
        let (among, grows) = match effects {
            [choose, Effect::Tap(Objects::Those)] => (chosen_in_any_number(choose)?, false),
            [
                choose,
                Effect::Tap(Objects::Those),
                Effect::Modify {
                    objects: Objects::This,
                    modifications: [by],
                    duration: Duration::EndOfTurn,
                },
            ] if *by == EACH => (chosen_in_any_number(choose)?, true),
            [
                choose,
                Effect::Tap(Objects::Those),
                Effect::GainLife {
                    player: Players::You,
                    amount: Amount::Times(each, Amount::ThatMany),
                },
            ] => {
                life = Some(*each);
                (chosen_in_any_number(choose)?, false)
            }
            _ => return None,
        };
        let tapped = self.several(among, false);
        if !grows && life.is_none() {
            return Some(vec![format!("tap any number of {tapped}")]);
        }
        let Objects::All {
            filter: Filter::All(parts),
            ..
        } = among
        else {
            return None;
        };
        let kind = parts.iter().find_map(|&part| {
            if let Filter::Types(set) = part {
                single(words::types(set))
            } else {
                None
            }
        })?;
        let then = if let Some(life) = life {
            format!("you gain {life} life for each {kind} tapped this way")
        } else {
            let this = self.objects(Objects::This);
            self.plural = false;
            format!("{this} gets +1/+1 until end of turn for each {kind} tapped this way")
        };
        Some(vec![format!("tap any number of {tapped}"), then])
    }

    /// "Mill that many cards. You may put any number of legendary and/or enchantment cards
    /// from among them into your hand. If you put no cards into your hand this way, ...". The
    /// cards are the ones you milled, so their owners' hands are yours.
    pub(super) fn any_number_from_milled(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            mill @ Effect::Mill {
                player: Players::You,
                ..
            },
            Effect::ChooseCards {
                player: Players::You,
                among: Objects::Matching(&Objects::Those, Filter::AnyOf(either)),
                count: Amount::Fixed(u8::MAX),
                limit: PickLimit::UpTo,
                ..
            },
            Effect::ReturnToHand(Objects::Those),
            Effect::If {
                condition: Condition::Not(&Condition::Did),
                then,
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        #[allow(
            clippy::wildcard_enum_match_arm,
            reason = "only supertypes and types are adjectives of \"cards\""
        )]
        let kinds = either
            .iter()
            .map(|&each| match each {
                Filter::Supertypes(set) => single(words::supertypes(set)),
                Filter::Types(set) => single(words::types(set)),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        let mut clauses = self.effect(&mill);
        clauses.push(format!(
            "you may put any number of {} cards from among them into your hand",
            words::list(&kinds, "and/or")
        ));
        let then = self.effect(then).join(" ");
        clauses.push(format!(
            "if you put no cards into your hand this way, {then}"
        ));
        Some(clauses)
    }

    /// "A Saga card and/or a land card": one card of each of `kinds`.
    pub(in crate::render) fn one_of_each_kind(
        &mut self,
        kinds: &[Filter],
        conjunction: &str,
    ) -> String {
        let each: Vec<String> = (kinds.iter())
            .map(|&kind| {
                let card = Kind::Card(None);
                self.noun(kind, card).indefinite(card)
            })
            .collect();
        words::list(&each, conjunction)
    }

    /// "Mill that many cards. You may put a Saga card and/or a land card from among them onto
    /// the battlefield."
    pub(super) fn one_of_each_from_milled(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            mill @ Effect::Mill {
                player: Players::You,
                ..
            },
            Effect::ChooseCards {
                player: Players::You,
                among: Objects::Matching(&Objects::Those, Filter::AnyOf(kinds)),
                limit: PickLimit::OneOfEach,
                ..
            },
            Effect::ReturnToBattlefield(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(&mill);
        let cards = self.one_of_each_kind(kinds, "and/or");
        clauses.push(format!(
            "you may put {cards} from among them onto the battlefield"
        ));
        Some(clauses)
    }

    /// "Return a nonland card of an opponent's choice from your graveyard to your hand": the
    /// controller chooses the opponent, and that player chooses the card, as the instruction is
    /// followed.
    pub(super) fn opponents_choice_returned(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            mill @ Effect::Mill {
                player: Players::You,
                ..
            },
            Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::Opponent,
                among: None,
            },
            Effect::Choose {
                player: Players::Chosen,
                among:
                    Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        players: &Players::You,
                        filter,
                    },
                optional: false,
                hidden: false,
                ..
            },
            Effect::ReturnToHand(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(&mill);
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).indefinite(kind);
        clauses.push(format!(
            "return {card} of an opponent's choice from your graveyard to your hand"
        ));
        Some(clauses)
    }

    /// "Return a creature card and a land card from your graveyard to your hand": one card of
    /// each kind, as many as there are, chosen as the instruction is followed.
    pub(super) fn most_of_each_returned(
        &mut self,
        choose: &Effect,
        act: &Effect,
    ) -> Option<String> {
        let (
            &Effect::ChooseCards {
                player: Players::You,
                among:
                    Objects::Matching(
                        &Objects::InZoneOf {
                            zone: Zone::Graveyard,
                            players: &Players::You,
                            filter: Filter::Any,
                        },
                        Filter::AnyOf(kinds),
                    ),
                limit: PickLimit::MostOfEach,
                ..
            },
            Effect::ReturnToHand(Objects::Those),
        ) = (choose, act)
        else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = true;
        Some(self.clause(Players::You, ("return", "returns"), |c| {
            let cards = c.one_of_each_kind(kinds, "and");
            format!("{cards} from your graveyard to your hand")
        }))
    }

    /// What a total of [`PickLimit::UpToTotal`] is said as: its number, or "X" and the clause
    /// that says what X is.
    pub(in crate::render) fn total_bound(&mut self, total: Amount) -> (String, String) {
        match total {
            Amount::Fixed(n) => (n.to_string(), String::new()),
            _ => (
                "X".to_owned(),
                format!(", where X is {}", self.amount(total)),
            ),
        }
    }

    /// "Return up to two creature cards with total mana value 4 or less from your graveyard to the
    /// battlefield": cards of your own graveyard chosen as the instruction is followed.
    pub(super) fn up_to_total_returned(&mut self, choose: &Effect, act: &Effect) -> Option<String> {
        let (
            &Effect::ChooseCards {
                player: Players::You,
                among:
                    Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        players: &Players::You,
                        filter,
                    },
                count,
                limit: PickLimit::UpToTotal(stat, total),
                ..
            },
            act,
        ) = (choose, act)
        else {
            return None;
        };
        let to = match act {
            Effect::ReturnToBattlefield(Objects::Those) => "the battlefield",
            Effect::ReturnToHand(Objects::Those) => "your hand",
            _ => return None,
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = true;
        Some(self.clause(Players::You, ("return", "returns"), |c| {
            let kind = Kind::Card(None);
            let noun = c.noun(filter, kind);
            // The most there can be is no limit at all: "any number of".
            let cards = if count == crate::Amount::Fixed(u8::MAX) {
                format!("any number of {}", noun.plural(kind))
            } else {
                let counted = c.count_of(count, &noun.singular(kind), &noun.plural(kind));
                format!("up to {counted}")
            };
            let (bound, where_x) = c.total_bound(*total);
            let stat = stat.name();
            format!(
                "{cards} with total {stat} {bound} or less from your graveyard to {to}{where_x}"
            )
        }))
    }

    /// "Return any number of cards with different mana values from your graveyard to your hand":
    /// cards of your own graveyard chosen with pairwise distinct values of a quality.
    pub(super) fn distinct_returned(&mut self, choose: &Effect, act: &Effect) -> Option<String> {
        let (
            &Effect::ChooseCards {
                player: Players::You,
                among:
                    Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        players: &Players::You,
                        filter,
                    },
                limit: PickLimit::Distinct(quality),
                ..
            },
            Effect::ReturnToHand(Objects::Those),
        ) = (choose, act)
        else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = true;
        let kind = Kind::Card(None);
        let cards = self.noun(filter, kind).plural(kind);
        let quality = quality.singular();
        Some(format!(
            "return any number of {cards} with different {quality}s from your graveyard to your \
             hand"
        ))
    }

    /// The objects of `among` in the plural, for a choice of any number of them: "other creatures you
    /// control", or with `unsaid` "other creatures".
    pub(in crate::render) fn several(&mut self, among: Objects, unsaid: bool) -> String {
        let among = if let Objects::Other(&Objects::All { zone, filter }) = among {
            let kind = Kind::of_zone(zone);
            format!("other {}", self.noun(filter, kind).plural(kind))
        } else {
            self.objects(among)
        };
        let said = among.strip_prefix("all ").unwrap_or(&among);
        if unsaid {
            said.strip_suffix(" you control").unwrap_or(said).to_owned()
        } else {
            said.to_owned()
        }
    }

    /// [`Ctx::any_number_and`] of a removal of counters, then "put a +1/+1 counter on this creature
    /// for each lore counter removed this way".
    pub(super) fn any_number_of_counters(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            choose,
            remove @ Effect::RemoveCounters {
                kind: Some(removed),
                ..
            },
            Effect::AddCounters {
                objects,
                kind,
                count: Amount::ThatMany,
            },
        ] = effects
        else {
            return None;
        };
        let first = self.any_number_and(choose, remove)?;
        self.may = false;
        let onto = self.objects(*objects);
        let (put, removed) = (kind.name(), removed.name());
        let second = self.clause(Players::You, ("put", "puts"), |_| {
            format!(
                "{} on {onto} for each {removed} counter removed this way",
                super::super::words::with_article(&format!("{put} counter"))
            )
        });
        Some(vec![first, second])
    }
}

/// Whether `among` is every Aura and Equipment you control, which a card says with "and".
fn auras_and_equipment(among: Objects) -> bool {
    let Objects::All {
        zone: Zone::Battlefield,
        filter:
            Filter::All(
                [
                    Filter::AnyOf([Filter::SubtypeWord(aura), Filter::SubtypeWord(equipment)]),
                    Filter::Whose(Players::You),
                ],
            ),
    } = among
    else {
        return false;
    };
    aura.read(&Words::NONE) == Subtype::Aura && equipment.read(&Words::NONE) == Subtype::Equipment
}

/// The only word of a set. A filter accepts any member of its set, so several words side by
/// side would say all of them at once.
fn single(mut words: Vec<String>) -> Option<String> {
    words.pop().filter(|_| words.is_empty())
}

/// What "any number of" is chosen among, where `choose` is that choice by its controller.
const fn chosen_in_any_number(choose: &Effect) -> Option<Objects> {
    if let Effect::ChooseCards {
        player: Players::You,
        among: among @ Objects::All { .. },
        count: Amount::Fixed(u8::MAX),
        limit: PickLimit::UpTo,
        ..
    } = *choose
    {
        Some(among)
    } else {
        None
    }
}
