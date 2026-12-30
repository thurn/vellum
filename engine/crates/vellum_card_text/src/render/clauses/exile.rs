//! Clauses written from an exile-until instruction and the instruction that follows it, and
//! from a run of exiles from one player's zones.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{list, with_article, zone_name};
use crate::effect::build::onto_battlefield_under;
use crate::effect::{Amount, CastTerms, Effect, ExileMatch, LibraryPosition, Objects, Players};

/// One card a run of exiles takes ([`Ctx::exile_run`]).
enum Exiled {
    /// The top cards of the player's library.
    Top(Objects),
    /// A card chosen at random from a zone of the player.
    AtRandom(crate::Zone, crate::Filter),
}

impl Ctx {
    /// "Target opponent exiles a card from their graveyard": another player chooses a card of
    /// their own graveyard as they carry out the exile.
    pub(super) fn chosen_from_own_graveyard_exiled(
        &mut self,
        choose: &Effect,
        exile: &Effect,
    ) -> Option<String> {
        let (
            &Effect::Choose {
                player,
                among:
                    Objects::InZoneOf {
                        zone: crate::Zone::Graveyard,
                        players,
                        filter,
                    },
                optional: false,
                hidden: false,
                prompt,
            },
            &Effect::Exile(Objects::Those),
        ) = (choose, exile)
        else {
            return None;
        };
        if player == Players::You || player != *players || prompt.most != 1 {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        Some(self.clause(player, ("exile", "exiles"), |c| {
            let kind = Kind::Card(None);
            let card = c.noun(filter, kind).indefinite(kind);
            format!("{card} from their graveyard")
        }))
    }

    /// "For each creature card exiled this way, create a token that's a copy of it", after the
    /// exile of the targets: the copies of what the instruction before moved, one of each. A
    /// delay after them names several: "sacrifice those tokens" (Foggy Swamp Visions).
    pub(in crate::render) fn copies_of_exiled(
        &mut self,
        previous: Option<&Effect>,
        effect: &Effect,
    ) -> Option<Vec<String>> {
        match (previous?, effect) {
            (
                Effect::Exile(Objects::Target(spec)),
                Effect::CreateCopies {
                    of: Objects::Those, ..
                },
            ) if self.target_is_plural(*spec) => Some(self.copy_each_exiled(*spec, effect)),
            (
                Effect::CreateCopies {
                    of: Objects::Those, ..
                },
                Effect::Delay {
                    ability,
                    object: Some(Objects::Those),
                    ..
                },
            ) => Some(self.delay(*ability, Some(Objects::Those), Some(true))),
            _ => None,
        }
    }

    /// "Exile up to one target Assassin creature card from your graveyard with a memory counter
    /// on it", "Exile the top card of each player's library with a collection counter on it": the
    /// counter goes on the card as it is exiled.
    pub(super) fn exiled_with_counter(&mut self, exile: &Effect, add: &Effect) -> Option<String> {
        if let (
            Effect::Exile(Objects::LibraryTop {
                players: Players::EachPlayer,
                count: Amount::Fixed(1),
            }),
            Effect::AddCounters {
                objects: Objects::Those,
                kind,
                count: Amount::Fixed(1),
            },
        ) = (exile, add)
        {
            let counter = with_article(&format!("{} counter", kind.name()));
            self.done_this_way = Some("exiled");
            return Some(format!(
                "exile the top card of each player's library with {counter} on it"
            ));
        }
        let (
            Effect::Exile(Objects::Target(spec)),
            &Effect::AddCounters {
                objects: Objects::Those,
                kind,
                count: Amount::Fixed(1),
            },
        ) = (exile, add)
        else {
            return None;
        };
        let target = self.targets.get(spec.index())?;
        if target.kind != crate::TargetKind::GraveyardCard || self.target_is_plural(*spec) {
            return None;
        }
        let exiled = self.effect(exile).pop()?;
        let counter = with_article(&format!("{} counter", kind.name()));
        Some(format!("{exiled} with {counter} on it"))
    }

    fn copy_each_exiled(&mut self, exiled: crate::SpecIx, copies: &Effect) -> Vec<String> {
        let filter = self
            .targets
            .get(exiled.index())
            .map_or(crate::Filter::Any, |spec| spec.filter);
        let card = self
            .noun(filter, Kind::Card(None))
            .singular(Kind::Card(None));
        self.plural = false;
        let mut clauses = self.effect(copies);
        if let Some(first) = clauses.first_mut() {
            first.insert_str(0, &format!("for each {card} exiled this way, "));
        }
        self.plural = true;
        clauses
    }

    /// "Exile up to one target nonland permanent and up to one target nonland permanent card
    /// from a graveyard": two exiles in a row, each of a target of its own, are one sentence.
    pub(super) fn exile_two_targets(&mut self, first: &Effect, second: &Effect) -> Option<String> {
        let ((Effect::Exile(one), Effect::Exile(other))
        | (Effect::ExileLinked(one), Effect::ExileLinked(other))) = (first, second)
        else {
            return None;
        };
        let (Objects::Target(a), Objects::Target(b)) = (*one, *other) else {
            return None;
        };
        let unsaid = |ctx: &Ctx, n: crate::SpecIx| ctx.mentioned.get(n.index()) == Some(&false);
        // "Exile target creature you control. For each other player, exile up to one ..."
        if !self.per_lead(*other).is_empty() {
            return None;
        }
        if a == b || !unsaid(self, a) || !unsaid(self, b) {
            return None;
        }
        let exile = self.exile_clauses(*one).join(" ");
        let other = self.taken_from(*other);
        self.plural = true;
        Some(format!("{exile} and {other}"))
    }

    /// "Target opponent exiles the top card of their library, a card at random from their
    /// graveyard, and a card at random from their hand" (Crabomination): two or more exiles
    /// with this object from one player's zones, said as one instruction, then the rest of
    /// `effects`. Each exile is of the top of the player's library, or of a card chosen at
    /// random from one of their zones and then exiled. A cast from the cards exiled with this
    /// object after it is "a spell from among cards exiled this way".
    pub(super) fn exile_run(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        if let Some(clauses) = self.exiles_in_turn(effects) {
            return Some(clauses);
        }
        let mut player: Option<Players> = None;
        let mut same = |players: Players| *player.get_or_insert(players) == players;
        let mut exiled = Vec::new();
        let mut rest = effects;
        loop {
            match rest {
                [
                    Effect::ExileLinked(top @ Objects::LibraryTop { players, .. }),
                    more @ ..,
                ] if same(**players) => {
                    exiled.push(Exiled::Top(*top));
                    rest = more;
                }
                [
                    Effect::ChooseAtRandom(Objects::InZoneOf {
                        zone,
                        players,
                        filter,
                    }),
                    Effect::ExileLinked(Objects::Those),
                    more @ ..,
                ] if same(**players) => {
                    exiled.push(Exiled::AtRandom(*zone, *filter));
                    rest = more;
                }
                _ => break,
            }
        }
        let player = player?;
        if exiled.len() < 2 {
            return None;
        }
        let clause = self.clause(player, ("exile", "exiles"), |c| {
            let whose = c.possessive(player);
            let cards: Vec<String> = exiled
                .iter()
                .map(|card| match *card {
                    Exiled::Top(top) => c.objects(top),
                    Exiled::AtRandom(zone, filter) => {
                        let kind = Kind::Card(None);
                        let card = c.noun(filter, kind).indefinite(kind);
                        format!("{card} at random from {whose} {}", zone_name(zone))
                    }
                })
                .collect();
            list(&cards, "and")
        });
        self.plural = true;
        self.linked_this_way = true;
        let mut clauses = vec![clause];
        clauses.extend(self.sequence(rest));
        Some(clauses)
    }

    /// "Exile the top card of each player's library. You may cast a spell from among those cards.":
    /// one spell of all the cards, then the rest of `effects`.
    pub(super) fn one_cast_of_each_top(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Exile(Objects::LibraryTop {
                players: Players::EachPlayer,
                count: Amount::Fixed(1),
            }),
            Effect::MayCast {
                player: Players::You,
                card: Objects::Those,
                terms,
                free_below: None,
                copy: false,
                any_number: false,
                within_x: false,
                instead: None,
                ..
            },
            rest @ ..,
        ] = effects
        else {
            return None;
        };
        if **terms != CastTerms::PLAIN {
            return None;
        }
        let mut clauses = vec![
            "exile the top card of each player's library".to_owned(),
            "you may cast a spell from among those cards".to_owned(),
        ];
        clauses.extend(self.sequence(rest));
        Some(clauses)
    }

    /// "Exile a card from a graveyard": you choose it among the cards in every graveyard as the
    /// ability resolves, and it is no target.
    pub(super) fn graveyard_card_exiled(
        &mut self,
        choose: &Effect,
        exile: &Effect,
    ) -> Option<String> {
        let Effect::Choose {
            player,
            among:
                Objects::All {
                    zone: crate::Zone::Graveyard,
                    filter,
                },
            optional: false,
            hidden: false,
            ..
        } = choose
        else {
            return None;
        };
        if !matches!(
            exile,
            Effect::Exile(Objects::Those) | Effect::ExileLinked(Objects::Those)
        ) {
            return None;
        }
        self.plural = false;
        Some(self.clause(*player, ("exile", "exiles"), |ctx| {
            let kind = Kind::Card(Some(crate::Zone::Graveyard));
            let card = ctx.noun(*filter, kind).indefinite(kind);
            format!("{card} from a graveyard")
        }))
    }

    /// "You may exile a creature card from your graveyard": an optional choice of one of your
    /// own cards as the ability resolves, which is then exiled.
    pub(super) fn own_graveyard_card_may_be_exiled(
        &mut self,
        choose: &Effect,
        exile: &Effect,
    ) -> Option<String> {
        let Effect::Choose {
            player: Players::You,
            among:
                Objects::InZoneOf {
                    zone: crate::Zone::Graveyard,
                    players: Players::You,
                    filter,
                },
            optional: true,
            hidden: false,
            prompt,
        } = choose
        else {
            return None;
        };
        if prompt.most != 1 || !matches!(exile, Effect::Exile(Objects::Those)) {
            return None;
        }
        self.plural = false;
        let kind = Kind::Card(Some(crate::Zone::Graveyard));
        let card = self.noun(*filter, kind).indefinite(kind);
        Some(format!("you may exile {card} from your graveyard"))
    }

    /// "Exile cards until one shares a type with that spell, then put all cards exiled
    /// this way on the bottom of the library in a random order".
    pub(super) fn exile_until_then_bottom(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        // "Put that card onto the battlefield and the rest on the bottom of your library": the rest
        // are the cards that the search passed.
        if let [
            Effect::ExileUntil {
                player: Players::You,
                matching:
                    matching @ ExileMatch::Card {
                        filter,
                        below: None,
                    },
                when_found: Effect::PutOntoBattlefield(put),
            },
            Effect::PutIntoLibrary {
                objects: Objects::Matching(Objects::Those, crate::Filter::Not(passed)),
                position: LibraryPosition::BottomRandom,
            },
            after @ ..,
        ] = effects
            && *passed == filter
            && **put == onto_battlefield_under(Objects::Those, Players::You)
        {
            let mut clauses = self.exile_until_clauses(Players::You, *matching, &Effect::NOTHING);
            clauses.push(
                "put that card onto the battlefield and the rest on the bottom of your library in \
                 a random order"
                    .to_owned(),
            );
            clauses.extend(self.sequence(after));
            return Some(clauses);
        }
        if let [
            Effect::ExileUntil {
                player: Players::ThatPlayer,
                matching: ExileMatch::SharesTypeWithTriggeringSpell,
                when_found,
            },
            Effect::PutIntoLibrary {
                objects: Objects::Those,
                position: LibraryPosition::BottomRandom,
            },
        ] = effects
        {
            let mut clauses = self.exile_until_clauses(
                Players::ThatPlayer,
                ExileMatch::SharesTypeWithTriggeringSpell,
                when_found,
            );
            clauses.push(format!(
                "then they put all cards exiled with {} on the bottom of their library in a random order",
                self.this,
            ));
            return Some(clauses);
        }
        // Of the cards exiled, only the one offered can have been cast. A target's library is
        // "that library", and "that player" exiles and puts back their own.
        if let [
            Effect::ExileUntil {
                player: player @ (Players::Target(_) | Players::ThatPlayer),
                matching: matching @ ExileMatch::Card { .. },
                when_found:
                    when_found @ Effect::MayCast {
                        card: Objects::Those,
                        ..
                    },
            },
            Effect::PutIntoLibrary {
                objects: Objects::Those,
                position: LibraryPosition::BottomRandom,
            },
        ] = effects
        {
            let mut clauses = self.exile_until_clauses(*player, *matching, when_found);
            let bottom = if matches!(player, Players::ThatPlayer) {
                "then that player puts the exiled cards that weren't cast this way on the \
                 bottom of their library in a random order"
            } else {
                "then put the exiled cards that weren't cast this way on the bottom of that \
                 library in a random order"
            };
            clauses.push(bottom.to_owned());
            return Some(clauses);
        }
        None
    }
}
