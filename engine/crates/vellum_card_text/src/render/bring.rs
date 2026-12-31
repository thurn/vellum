//! Templates for [`Effect::Bring`](crate::Effect::Bring): a search that reaches outside the
//! game, exiling from a library until several cards match, and X/X tokens that arrive tapped or
//! attacking.

use super::Ctx;
use super::filters::Kind;
use super::words::{list, number, with_article};
use crate::counter::CounterKind;
use crate::effect::{Amount, Bring, Effect, Objects, Players, PutOnto};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    #[allow(clippy::too_many_lines)] // One exhaustive match, an arm per instruction.
    pub(super) fn bring(&mut self, bring: &Bring) -> Vec<String> {
        match *bring {
            Bring::SearchZonesOrOutside { filter } => self.search_or_outside(filter),
            Bring::WishOrExile { filter } => self.wish_or_exile(filter),
            Bring::WishTwoDifferentOpponentChooses => {
                self.may = true;
                vec![
                    "you may reveal exactly two cards you own with different names from outside \
                     the game"
                        .to_owned(),
                    "an opponent chooses one of them".to_owned(),
                    "you put that card into your hand".to_owned(),
                ]
            }
            Bring::SearchOutsideSplit {
                filter,
                count,
                keep,
            } => self.search_outside_split(filter, count, keep),
            Bring::ExileUntilCastOne {
                player,
                filter,
                matches,
                ..
            } => self.exile_until_cast_one(player, filter, matches),
            Bring::ExileUntilToHand {
                player,
                hit,
                repeat_at,
            } => self.exile_until_to_hand(player, hit, repeat_at),
            Bring::CopiesBlocking(player, attackers) => {
                vec![self.create_blocking_copies(player, attackers)]
            }
            Bring::PlayFromOutsideThisTurn => {
                vec!["you may play a card you own from outside the game this turn".to_owned()]
            }
            Bring::CastAnyNumberFromOutsideFree { filter } => {
                let spells = self.noun(*filter, Kind::Spell).plural(Kind::Spell);
                vec![format!(
                    "cast any number of {spells} from among cards you own outside the game without \
                     paying their mana costs"
                )]
            }
            Bring::OpenAttractions { player, count } => {
                vec![self.open_attractions(player, count)]
            }
            Bring::ExchangeHandAndLibrary(player) => {
                let whose = self.possessive(player);
                vec![self.clause(player, ("exchange", "exchanges"), |_| {
                    format!("{whose} hand and library")
                })]
            }
            Bring::SizedTokensArriving(sized, arrival) => {
                vec![self.sized_tokens_arriving(sized, *arrival)]
            }
            Bring::SizedTokensOfChosen(sized) => vec![self.sized_tokens_of_chosen(sized)],
            Bring::TokenWithSizeArriving {
                token,
                power,
                toughness,
                arrival,
            } => vec![self.token_with_size(token, (power, toughness), *arrival)],
            Bring::TokenWithStats { token, from } => {
                vec![self.token_with_stats(token, from)]
            }
            Bring::ReturnCountedByType { put, only } => {
                let returned = self.put_onto(&PutOnto {
                    counters: &[],
                    ..*put
                });
                let types: Vec<Filter> = only.iter().map(|&(_, t)| Filter::Types(t)).collect();
                let only: Vec<_> = (only.iter().zip(&types))
                    .map(|(&(kind, _), filter)| (kind, filter))
                    .collect();
                let counters = self.additional_counters(put, &only);
                vec![returned, format!("each of them enters with {counters}")]
            }
            Bring::ReturnCountedByFilter { put, only } => self.return_counted_by_filter(put, only),
            Bring::PutBlocking { put, attacker } => {
                vec![format!(
                    "{} blocking {}",
                    self.put_onto(put),
                    self.objects(attacker)
                )]
            }
            Bring::IntoCommandZone(Objects::InZoneOf {
                zone: Zone::Battlefield,
                players,
                filter: Filter::Commander,
            }) => vec![self.commanders_return(*players)],
            Bring::IntoCommandZone(objects) => {
                vec![self.acts(("return", "returns"), objects, " to the command zone")]
            }
            Bring::ExileNoting(objects) => self.exile_noting(objects),
            Bring::ReturnNoted(put) => vec![format!(
                "{} with the noted number and kind of counters on it",
                self.put_onto(put)
            )],
            Bring::ExileUntilLeaves { objects, anchor } => {
                let exile = self.acts(("exile", "exiles"), objects, "");
                vec![format!(
                    "{exile} until {} leaves the battlefield",
                    self.objects(anchor)
                )]
            }
        }
    }

    /// "Exile target creature and all Auras attached to it. Note the number and kind of counters that
    /// were on that creature."
    fn exile_noting(&mut self, objects: Objects) -> Vec<String> {
        let mut said = self.exile_clauses(objects);
        let creature = if let Objects::And(&Objects::Target(spec), _) = objects
            && let Some(target) = self.targets.get(spec.index())
        {
            self.noun(target.filter, Kind::Permanent).that_permanent()
        } else {
            self.objects(objects)
        };
        said.push(format!(
            "note the number and kind of counters that were on {creature}"
        ));
        said
    }

    /// "Open an Attraction."
    fn open_attractions(&mut self, player: Players, count: u8) -> String {
        self.clause(player, ("open", "opens"), |_| match count {
            1 => "an Attraction".to_owned(),
            n => format!("{} Attractions", number(n)),
        })
    }

    /// "Target player returns each commander they control from the battlefield to the command
    /// zone."
    fn commanders_return(&mut self, players: Players) -> String {
        self.clause(players, ("return", "returns"), |_| {
            let whose = if players == Players::You {
                "you"
            } else {
                "they"
            };
            format!("each commander {whose} control from the battlefield to the command zone")
        })
    }

    /// "You may put a creature card from your hand onto the battlefield blocking that creature": a
    /// hidden pick of cards ([`Self::hidden_put`]) and the instruction that puts them there. `None`
    /// for any other pair.
    pub(super) fn hidden_put_blocking(&mut self, choose: &Effect, next: &Effect) -> Option<String> {
        let Effect::Bring(Bring::PutBlocking { put, attacker }) = *next else {
            return None;
        };
        let said = self.hidden_put(choose, &Effect::PutOntoBattlefield(put))?;
        Some(format!("{said} blocking {}", self.objects(attacker)))
    }

    /// "You may put a commander you own from the command zone onto the battlefield": a pick among the
    /// commanders there ([`crate::your_commander_in_command_zone`]) and the instruction that puts
    /// the one picked onto the battlefield. `None` for any other pair.
    pub(super) fn commander_put(&mut self, choose: &Effect, next: &Effect) -> Option<String> {
        let (
            &Effect::Choose {
                player,
                among,
                optional: true,
                ..
            },
            &Effect::PutOntoBattlefield(put),
        ) = (choose, next)
        else {
            return None;
        };
        if among != crate::your_commander_in_command_zone()
            || put.objects != Objects::Those
            || put.under.is_some()
        {
            return None;
        }
        self.may = true;
        let tapped = if put.tapped { " tapped" } else { "" };
        self.put_from_hand = Some("it".to_owned());
        Some(self.clause(player, ("put", "puts"), |_| {
            format!("a commander you own from the command zone onto the battlefield{tapped}")
        }))
    }

    /// "You may put a creature or Spacecraft card from your hand onto the battlefield. It enters with
    /// X additional +1/+1 counters on it if it's a creature": a hidden pick of a card
    /// ([`Self::hidden_put`]) and the instruction that puts it there with counters for what it is.
    pub(super) fn hidden_put_counted(&mut self, choose: &Effect, next: &Effect) -> Option<String> {
        let Effect::Bring(Bring::ReturnCountedByFilter { put, only }) = *next else {
            return None;
        };
        let bare: &'static PutOnto = Box::leak(Box::new(PutOnto {
            counters: &[],
            ..*put
        }));
        let said = self.hidden_put(choose, &Effect::PutOntoBattlefield(bare))?;
        // "If its mana cost contains {X}, it enters with a number of +1/+1 counters on it".
        if let &[(kind, Filter::ManaCostHasX)] = only
            && let &[(given, amount)] = put.counters
            && given == kind
        {
            let counters = self.arrival_counters(&[(kind, amount)]);
            return Some(format!(
                "{said}. If its mana cost contains {{X}}, it enters with {counters} on it"
            ));
        }
        let counters = self.additional_counters(put, only);
        Some(format!("{said}. It enters with {counters}"))
    }

    /// Renders [`Bring::ReturnCountedByFilter`]: singular targets read "if a <filter> enters this
    /// way, it enters with ..."; plural returns read "each of them enters with ...".
    fn return_counted_by_filter(
        &mut self,
        put: &PutOnto,
        only: &[(CounterKind, &Filter)],
    ) -> Vec<String> {
        let returned = self.put_onto(&PutOnto {
            counters: &[],
            ..*put
        });
        if !self.is_plural(put.objects)
            && let &[(kind, filter)] = only
            && let &[(c_kind, amount)] = put.counters
            && c_kind == kind
        {
            let noun = self.noun(*filter, Kind::Permanent);
            let counters = self.additional_counter(kind, amount, &[]);
            return vec![
                returned,
                format!(
                    "if {} enters this way, it enters with {counters}",
                    noun.indefinite(Kind::Permanent)
                ),
            ];
        }
        let counters = self.additional_counters(put, only);
        vec![returned, format!("each of them enters with {counters}")]
    }

    /// Each kind of counter that `put` gives, and what `only` says it asks of the permanent.
    fn additional_counters(&mut self, put: &PutOnto, only: &[(CounterKind, &Filter)]) -> String {
        let counters: Vec<String> = (put.counters.iter())
            .map(|&(kind, amount)| self.additional_counter(kind, amount, only))
            .collect();
        list(&counters, "and")
    }

    /// "An additional +1/+1 counter on it if it's a creature": one kind of counter that a permanent
    /// is given as it enters, and what `only` says it must be.
    pub(super) fn additional_counter(
        &mut self,
        kind: CounterKind,
        amount: Amount,
        only: &[(CounterKind, &Filter)],
    ) -> String {
        let counters = self.arrival_counters(&[(kind, amount)]);
        let (number, counters) = counters.split_once(' ').unwrap_or(("", &counters));
        let number = if matches!(number, "a" | "an") {
            "an"
        } else {
            number
        };
        let condition = only.iter().find(|&&(limited, _)| limited == kind);
        let condition = condition.map_or_else(String::new, |&(_, filter)| {
            let noun = self.noun(*filter, Kind::Permanent);
            format!(" if it's {}", noun.indefinite(Kind::Permanent))
        });
        format!("{number} additional {counters} on it{condition}")
    }

    /// "Search your library, graveyard, and/or outside the game for an instant or sorcery card
    /// you own, reveal it, and put it into your hand. If you search your library this way,
    /// shuffle."
    fn search_or_outside(&mut self, filter: Filter) -> Vec<String> {
        let search = self.clause(Players::You, ("search", "searches"), |c| {
            let noun = c.noun(filter, Kind::Card(None)).singular(Kind::Card(None));
            format!(
                "your library, graveyard, and/or outside the game for {} you own, reveal it, \
                 and put it into your hand",
                with_article(&noun)
            )
        });
        vec![
            search,
            "if you search your library this way, shuffle".to_owned(),
        ]
    }

    /// "Search your library and/or outside the game for exactly four legendary creature cards
    /// you own with different names, then reveal those cards."
    fn search_outside_split(&mut self, filter: Filter, count: u8, keep: u8) -> Vec<String> {
        let search = self.clause(Players::You, ("search", "searches"), |c| {
            let cards = c.noun(filter, Kind::Card(None)).plural(Kind::Card(None));
            format!(
                "your library and/or outside the game for exactly {} {cards} you own with \
                 different names, then reveal those cards",
                number(count)
            )
        });
        vec![
            search,
            format!("an opponent chooses {} of them", number(keep)),
            "put the chosen cards into your hand and shuffle the rest into your library".to_owned(),
        ]
    }

    /// "You may reveal an artifact card you own from outside the game or choose a face-up
    /// artifact card you own in exile. Put that card into your hand."
    fn wish_or_exile(&mut self, filter: Filter) -> Vec<String> {
        self.may = true;
        let reveal = self.clause(Players::You, ("reveal", "reveals"), |c| {
            let noun = c.noun(filter, Kind::Card(None)).singular(Kind::Card(None));
            format!(
                "{} you own from outside the game or choose a face-up {noun} you own in exile",
                with_article(&noun)
            )
        });
        vec![reveal, "put that card into your hand".to_owned()]
    }

    /// "Exile cards from the top of your library until you exile two nonland cards with mana
    /// value 4 or less. You may cast one of those two cards without paying its mana cost. Put
    /// one of them into your hand. Then put the other cards exiled this way on the bottom of
    /// your library in a random order."
    fn exile_until_cast_one(
        &mut self,
        player: Players,
        filter: Filter,
        matches: u8,
    ) -> Vec<String> {
        let count = number(matches);
        let whose = self.possessive(player);
        let cards = self.noun(filter, Kind::Card(None)).plural(Kind::Card(None));
        vec![
            self.clause(player, ("exile", "exiles"), |_| {
                format!("cards from the top of {whose} library until you exile {count} {cards}")
            }),
            format!("you may cast one of those {count} cards without paying its mana cost"),
            "put one of them into your hand".to_owned(),
            format!(
                "then put the other cards exiled this way on the bottom of {whose} library in a \
                 random order"
            ),
        ]
    }

    /// "Exile cards from the top of your library until you exile a nonland card, then put that
    /// card into your hand. If the card's mana value is 4 or greater, repeat this process."
    fn exile_until_to_hand(&mut self, player: Players, hit: Filter, repeat_at: u8) -> Vec<String> {
        self.done_this_way = Some("put into your hand");
        let whose = self.possessive(player);
        let card = self.noun(hit, Kind::Card(None)).singular(Kind::Card(None));
        let card = with_article(&card);
        let until = self.clause(player, ("exile", "exiles"), |_| {
            format!("cards from the top of {whose} library until you exile {card}")
        });
        vec![
            format!("{until}, then put that card into {whose} hand"),
            format!("if the card's mana value is {repeat_at} or greater, repeat this process"),
        ]
    }
}

/// "As you cascade, you may put a land card from among the exiled cards onto the battlefield
/// tapped" ([`vellum_card::Governed::LandDuringCascade`]), of the players `who` names.
pub(super) fn land_during_cascade(who: &str) -> String {
    format!(
        "as {who} cascade, {who} may put a land card from among the exiled cards onto the \
         battlefield tapped"
    )
}
