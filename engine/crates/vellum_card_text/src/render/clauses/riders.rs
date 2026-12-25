//! Clauses written from a choice among objects a filter names, whose text is one sentence with what
//! is done to them: a creature sacrificed, up to X cards put from a hand onto the battlefield, and
//! a permanent exiled and returned together with another.

use super::super::Ctx;
use super::super::conditions::without_you;
use super::super::filters::Kind;
use super::super::words::with_article;
use crate::Zone;
use crate::counter::CounterKind;
use crate::effect::{Amount, Effect, Objects, PickLimit, Players, PutOnto};

impl Ctx {
    /// "You may sacrifice a creature that saddled it this turn": one permanent chosen and
    /// sacrificed. A player sacrifices only what they control (see CR 701.21a), which goes unsaid.
    pub(super) fn one_sacrificed(&mut self, choose: &Effect, act: &Effect) -> Option<String> {
        let (
            &Effect::Choose {
                player: Players::You,
                among:
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter,
                    },
                optional,
                hidden: false,
                ..
            },
            Effect::Sacrifice(Objects::Those),
        ) = (choose, act)
        else {
            return None;
        };
        let filter = without_you(filter)?;
        self.may |= optional;
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        Some(self.clause(Players::You, ("sacrifice", "sacrifices"), |c| {
            let noun = c.noun(filter, Kind::Permanent);
            // "The sacrificed creature" is named by its type alone.
            let one = noun.singular(Kind::Permanent);
            c.sacrificed = (one.split(" that ").next()).map(str::to_owned);
            noun.indefinite(Kind::Permanent)
        }))
    }

    /// Sumala Sentry's "put a +1/+1 counter on it and a +1/+1 counter on this creature": one
    /// counter each on what the trigger is about and on the source.
    pub(super) fn counter_on_it_and_this(
        &mut self,
        first: &Effect,
        second: &Effect,
    ) -> Option<String> {
        let (
            &Effect::AddCounters {
                objects: Objects::TriggeredOn,
                kind,
                count: Amount::Fixed(1),
            },
            &Effect::AddCounters {
                objects: Objects::This,
                kind: other,
                count: Amount::Fixed(1),
            },
        ) = (first, second)
        else {
            return None;
        };
        let one = |kind: CounterKind| format!("{} counter", with_article(kind.name()));
        let this = self.objects(Objects::This);
        Some(format!(
            "put {} on it and {} on {this}",
            one(kind),
            one(other)
        ))
    }

    /// Worldsoul's Rage's "put up to X land cards from your hand and/or graveyard onto the
    /// battlefield tapped": one choice over both zones, whose cards are then only moved.
    pub(super) fn put_up_to_from_hand_or_graveyard(
        &mut self,
        choose: &Effect,
        put: &Effect,
    ) -> Option<String> {
        let (
            &Effect::ChooseCards {
                player: Players::You,
                among: Objects::And(hand, buried),
                count,
                limit: PickLimit::UpTo,
                ..
            },
            &Effect::PutOntoBattlefield(&PutOnto {
                objects: Objects::Those,
                under: Some(Players::You) | None,
                tapped,
                linked: false,
                attacking: None,
                attacking_if: None,
                counters: &[],
                changed: &[],
            }),
        ) = (choose, put)
        else {
            return None;
        };
        let (
            &Objects::InZoneOf {
                zone: Zone::Hand,
                players: &Players::You,
                filter,
            },
            &Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: &Players::You,
                filter: same,
            },
        ) = (hand, buried)
        else {
            return None;
        };
        if filter != same {
            return None;
        }
        let kind = Kind::Card(None);
        let cards = self.noun(filter, kind).plural(kind);
        let count = self.count_of(count, "one", "");
        let count = count.trim_end();
        let tapped = if tapped { " tapped" } else { "" };
        self.plural = true;
        Some(format!(
            "put up to {count} {cards} from your hand and/or graveyard onto the battlefield{tapped}"
        ))
    }

    /// "Draw X cards, then put up to X land cards from your hand onto the battlefield tapped, where
    /// X is the sacrificed creature's power."
    pub(super) fn draw_and_put_up_to(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Draw {
                player: Players::You,
                count: drawn,
            },
            Effect::ChooseCards {
                player: Players::You,
                among:
                    Objects::InZoneOf {
                        zone: Zone::Hand,
                        players: Players::You,
                        filter,
                    },
                count,
                limit: crate::PickLimit::UpTo,
                ..
            },
            Effect::PutOntoBattlefield(PutOnto {
                objects: Objects::Those,
                under: None,
                tapped,
                linked: false,
                attacking: None,
                counters: [],
                changed: [],
                attacking_if: None,
            }),
        ] = effects
        else {
            return None;
        };
        if drawn != count {
            return None;
        }
        let kind = Kind::Card(None);
        let cards = self.noun(*filter, kind).plural(kind);
        let tapped = if *tapped { " tapped" } else { "" };
        let x = self.amount(*count);
        self.plural = true;
        Some(vec![format!(
            "draw X cards, then put up to X {cards} from your hand onto the battlefield{tapped}, \
             where X is {x}"
        )])
    }

    /// "Exile it and up to one creature that saddled it this turn, then return those cards to the
    /// battlefield under their owner's control."
    pub(super) fn exiled_together_and_returned(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::Choose {
                player: Players::You,
                among:
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter,
                    },
                optional: true,
                hidden: false,
                prompt,
            },
            Effect::Exile(Objects::And(Objects::Carried, Objects::Those)),
            Effect::ReturnToBattlefield(Objects::Those),
        ] = effects
        else {
            return None;
        };
        if prompt.most != 1 {
            return None;
        }
        let chosen = self
            .noun(*filter, Kind::Permanent)
            .singular(Kind::Permanent);
        self.plural = true;
        Some(vec![format!(
            "exile it and up to one {chosen}, then return those cards to the battlefield under \
             their owner's control"
        )])
    }
}
