//! A pick among the cards a set holds that pass a filter, then the card picked put onto the
//! battlefield: "put a creature card from among them onto the battlefield".

use super::Ctx;
use super::filters::Kind;
use super::words::with_article;
use crate::Filter;
use crate::Zone;
use crate::continuous::Modification;
use crate::effect::{
    Amount, Attacking, Comparison, Condition, Defenders, Effect, Objects, Players, PutOnto,
};

impl Ctx {
    /// "Put a creature card from among them onto the battlefield with three +1/+1 counters on
    /// it": a pick among the members of a set that pass a filter ([`Objects::Matching`]),
    /// then the card picked put onto the battlefield under its owner's control. The set is
    /// "them" when the instruction before revealed or exiled it. `None` for any other pair.
    pub(super) fn chosen_put(
        &mut self,
        previous: Option<&Effect>,
        choose: &Effect,
        next: &Effect,
    ) -> Option<String> {
        if let Some(clause) = self
            .put_from_hand_or_graveyard(choose, next)
            .or_else(|| self.put_discarded(choose, next))
            .or_else(|| self.put_from_hand_attached(choose, next))
            .or_else(|| self.return_from_graveyard(choose, next))
            .or_else(|| self.return_one_of_carried(choose, next))
            .or_else(|| self.put_from_look_with_counters(choose, next))
        {
            return Some(clause);
        }
        let (
            &Effect::Choose {
                player,
                among: among @ Objects::Matching(set, filter),
                optional,
                hidden: false,
                ..
            },
            &Effect::PutOntoBattlefield(&PutOnto {
                objects: Objects::Those,
                under,
                tapped,
                linked: false,
                attacking,
                counters,
                changed,
                attacking_if: None,
                counters_if: None,
            }),
        ) = (choose, next)
        else {
            return None;
        };
        let added = self.added_type(changed)?;
        let attacks = match attacking {
            None => false,
            // The controller chooses what it attacks, which goes unsaid.
            Some(Attacking::Players(Defenders::EachOpponent)) => {
                tapped && *set == Objects::ExiledWithThis
            }
            Some(_) => return None,
        };
        if attacks != attacking.is_some() {
            return None;
        }
        // "Return a creature card put into a graveyard this way to the battlefield under your
        // control" (Zero Point Ballad): a card that was on the battlefield returns there.
        if *set == Objects::DestroyedBySpell && counters.is_empty() && added.is_empty() {
            let tapped = if tapped { " tapped" } else { "" };
            let control = under_control(under);
            self.may |= optional;
            self.discarded = None;
            self.those_named = None;
            self.plural = false;
            return Some(self.clause(player, ("return", "returns"), |c| {
                let card = c.one_of(among);
                format!("{card} to the battlefield{tapped}{control}")
            }));
        }
        // "Put a creature card exiled with this creature onto the battlefield under your
        // control" (Emperor of Bones): the pick is among the cards this object exiled, which
        // the text says as a phrase on the noun, not as "from among".
        let linked_exile = *set == Objects::ExiledWithThis;
        let said = matches!(previous, Some(&(Effect::Reveal(o) | Effect::Exile(o))) if o == *set);
        self.may |= optional;
        let tapped = if tapped && !attacks { " tapped" } else { "" };
        let counters = if counters.is_empty() {
            String::new()
        } else {
            format!(" with {} on it", self.arrival_counters(counters))
        };
        let kind = Kind::of_matching(*set);
        let clause = self.clause(player, ("put", "puts"), |c| {
            let noun = c.noun(filter, kind);
            let used = linked_exile && c.crafted;
            let noun = if used {
                with_article(&format!("exiled {}", noun.singular(kind)))
            } else {
                noun.indefinite(kind)
            };
            let among = if used {
                format!("used to craft {}", c.this_word())
            } else if said {
                "them".to_owned()
            } else if linked_exile {
                format!("exiled with {}", c.this_word())
            } else {
                c.objects(*set)
            };
            let control = under_control(under);
            if linked_exile {
                // Attacking is said after whose control it is under.
                let attacks = if attacks { " tapped and attacking" } else { "" };
                format!("{noun} {among} onto the battlefield{tapped}{control}{attacks}{counters}")
            } else {
                format!("{noun} from among {among} onto the battlefield{tapped}{control}{counters}")
            }
        });
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        if linked_exile {
            // One card was put, so Oracle text names it "it" after: "It gains haste.
            // Sacrifice it at the beginning of the next end step."
            self.put_from_hand = Some("it".to_owned());
        }
        Some(clause + &added)
    }

    /// ". That creature is a Nightmare in addition to its other types", of a card that
    /// arrives with a subtype added, or nothing. `None` for any other change.
    fn added_type(&self, changed: &[Modification]) -> Option<String> {
        match changed {
            [] => Some(String::new()),
            &[Modification::AddSubtypeWord(word)] => {
                let subtype = with_article(word.read(&self.words).name());
                Some(format!(
                    ". That creature is {subtype} in addition to its other types"
                ))
            }
            _ => None,
        }
    }

    /// "Put up to one land card discarded this way onto the battlefield tapped under your control":
    /// an optional pick among what the discard before put into a public zone.
    fn put_discarded(&mut self, choose: &Effect, next: &Effect) -> Option<String> {
        let (
            &Effect::Choose {
                player: Players::You,
                among: Objects::Matching(Objects::Discarded, filter),
                optional: true,
                hidden: false,
                ..
            },
            &Effect::PutOntoBattlefield(&PutOnto {
                objects: Objects::Those,
                under,
                tapped,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ) = (choose, next)
        else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).singular(kind);
        let tapped = if tapped { " tapped" } else { "" };
        let control = under_control(under);
        Some(format!(
            "put up to one {card} discarded this way onto the battlefield{tapped}{control}"
        ))
    }

    /// An optional pick from the look. Its mana value in the library determines
    /// whether it enters with additional counters.
    fn put_from_look_with_counters(&mut self, choose: &Effect, next: &Effect) -> Option<String> {
        let (
            &Effect::Choose {
                player: Players::You,
                among: Objects::Matching(Objects::LookedAt, filter),
                optional: true,
                ..
            },
            &Effect::PutOntoBattlefield(&PutOnto {
                objects: Objects::Those,
                under: Some(Players::You) | None,
                tapped: false,
                linked: false,
                attacking: None,
                counters:
                    [
                        (
                            kind,
                            Amount::If {
                                condition:
                                    Condition::Compare(
                                        Amount::ManaValue(Objects::Those),
                                        Comparison::AtMost,
                                        Amount::Fixed(limit),
                                    ),
                                then: Amount::Fixed(count),
                                otherwise: Amount::Fixed(0),
                            },
                        ),
                    ],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ) = (choose, next)
        else {
            return None;
        };
        let card = Kind::Card(None);
        let noun = self.noun(filter, card).indefinite(card);
        let counters = self.count_of(
            Amount::Fixed(*count),
            &format!("additional {} counter", kind.name()),
            &format!("additional {} counters", kind.name()),
        );
        self.plural = false;
        Some(format!(
            "you may put {noun} from among them onto the battlefield. If that card has mana value {limit} or less, it enters with {counters} on it"
        ))
    }

    /// "Return one of them to the battlefield tapped under its owner's control with a flying
    /// counter on it": a pick among the cards carried by a batched dies trigger, then the chosen
    /// card returned to the battlefield.
    fn return_one_of_carried(&mut self, choose: &Effect, next: &Effect) -> Option<String> {
        let (
            &Effect::Choose {
                player: Players::You,
                among: Objects::Carried,
                optional,
                hidden: false,
                prompt,
            },
            &Effect::PutOntoBattlefield(&PutOnto {
                objects: Objects::Those,
                under,
                tapped,
                linked: false,
                attacking: None,
                counters,
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ) = (choose, next)
        else {
            return None;
        };
        if prompt.most > 1 || !self.trigger.is_some_and(crate::Trigger::is_batched_dies) {
            return None;
        }
        self.may |= optional;
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        let tapped = if tapped { " tapped" } else { "" };
        let control = match under {
            Some(Players::You) => " under your control",
            None => " under its owner's control",
            _ => return None,
        };
        let counters = if counters.is_empty() {
            String::new()
        } else {
            format!(" with {} on it", self.arrival_counters(counters))
        };
        Some(self.clause(Players::You, ("return", "returns"), |_| {
            format!("one of them to the battlefield{tapped}{control}{counters}")
        }))
    }

    /// "Return a land card from your graveyard to the battlefield tapped" (Blossoming
    /// Tortoise): a card chosen as the ability resolves, not a target, that is only moved.
    fn return_from_graveyard(&mut self, choose: &Effect, next: &Effect) -> Option<String> {
        // A card returned under its owner's control, from your own graveyard, is put there as
        // you would put it.
        static PLAIN: PutOnto = PutOnto {
            objects: Objects::Those,
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        };
        const PUT: Effect = Effect::PutOntoBattlefield(&PLAIN);
        let own = matches!(
            choose,
            Effect::Choose {
                among: Objects::InZoneOf {
                    players: Players::You,
                    ..
                },
                ..
            }
        );
        let put = match next {
            Effect::ReturnToBattlefield(Objects::Those) if own => &PUT,
            _ => next,
        };
        let (
            &Effect::Choose {
                player: Players::You,
                among:
                    Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        players,
                        filter,
                    },
                optional,
                hidden: false,
                ..
            },
            &Effect::PutOntoBattlefield(&PutOnto {
                objects: Objects::Those,
                under,
                tapped,
                linked: false,
                attacking: None,
                counters,
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ) = (choose, put)
        else {
            return None;
        };
        // Only a return to your own battlefield is worded with counters.
        if !counters.is_empty() && !matches!((players, under), (Players::You, None)) {
            return None;
        }
        let counters = if counters.is_empty() {
            String::new()
        } else {
            format!(" with {} on it", self.arrival_counters(counters))
        };
        let tapped = if tapped { " tapped" } else { "" };
        if matches!((players, under), (Players::You, None)) {
            self.may |= optional;
            self.discarded = None;
            self.those_named = None;
            self.plural = false;
            return Some(self.clause(Players::You, ("return", "returns"), |c| {
                let kind = Kind::Card(None);
                let noun = c.noun(filter, kind).indefinite(kind);
                format!("{noun} from your graveyard to the battlefield{tapped}{counters}")
            }));
        }
        if let (Players::Target(_) | Players::ThatPlayer, Some(Players::You)) = (*players, under) {
            self.may |= optional;
            self.discarded = None;
            self.those_named = None;
            self.plural = false;
            let whose = self.possessive(*players);
            return Some(self.clause(Players::You, ("put", "puts"), |c| {
                let kind = Kind::Card(None);
                let noun = c.noun(filter, kind).indefinite(kind);
                format!(
                    "{noun} from {whose} graveyard onto the battlefield under your control{tapped}"
                )
            }));
        }
        None
    }

    /// "You may put an Aura card from your hand onto the battlefield attached to it" (Holy
    /// Avenger): a pick among the cards of your hand that could enchant the host, then the
    /// card picked put onto the battlefield attached to it. That it could enchant the host is
    /// what attaching it says, so the words don't repeat it.
    fn put_from_hand_attached(&mut self, choose: &Effect, next: &Effect) -> Option<String> {
        let (
            &Effect::Choose {
                player: Players::You,
                among:
                    Objects::InZoneOf {
                        zone: Zone::Hand,
                        players: &Players::You,
                        filter: Filter::All(&[kept, Filter::CouldEnchant(could)]),
                    },
                optional,
                ..
            },
            &Effect::PutOntoAttached {
                put:
                    &PutOnto {
                        objects: Objects::Those,
                        under: None,
                        tapped: false,
                        linked: false,
                        attacking: None,
                        counters: [],
                        changed: [],
                        attacking_if: None,
                        counters_if: None,
                    },
                host: &Filter::OneOf(host),
            },
        ) = (choose, next)
        else {
            return None;
        };
        if could != host {
            return None;
        }
        self.may |= optional;
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        let host = self.objects(*host);
        Some(self.clause(Players::You, ("put", "puts"), |c| {
            let kind = Kind::Card(None);
            let noun = c.noun(kept, kind).indefinite(kind);
            format!("{noun} from your hand onto the battlefield attached to {host}")
        }))
    }

    /// "You may put a land card from your hand or graveyard onto the battlefield": a pick
    /// among the cards of both zones that pass one filter.
    fn put_from_hand_or_graveyard(&mut self, choose: &Effect, next: &Effect) -> Option<String> {
        let (
            &Effect::Choose {
                player: Players::You,
                among:
                    Objects::And(
                        &Objects::InZoneOf {
                            zone: Zone::Hand,
                            players: &Players::You,
                            filter,
                        },
                        &Objects::InZoneOf {
                            zone: Zone::Graveyard,
                            players: &Players::You,
                            filter: other,
                        },
                    ),
                optional,
                ..
            },
            &Effect::PutOntoBattlefield(&PutOnto {
                objects: Objects::Those,
                under: Some(Players::You),
                tapped,
                linked: false,
                attacking: None,
                counters,
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ) = (choose, next)
        else {
            return None;
        };
        if filter != other {
            return None;
        }
        self.may |= optional;
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        let tapped = if tapped { " tapped" } else { "" };
        let counters = if counters.is_empty() {
            String::new()
        } else {
            format!(" with {} on it", self.arrival_counters(counters))
        };
        Some(self.clause(Players::You, ("put", "puts"), |c| {
            let kind = Kind::Card(None);
            let noun = c.noun(filter, kind).indefinite(kind);
            if counters.is_empty() {
                format!("{noun} from your hand or graveyard onto the battlefield{tapped}")
            } else {
                format!("{noun} onto the battlefield{tapped} from your hand or graveyard{counters}")
            }
        }))
    }
}

/// " under your control", or nothing where a card goes to its owner.
fn under_control(under: Option<Players>) -> &'static str {
    match under {
        Some(Players::You) => " under your control",
        _ => "",
    }
}
