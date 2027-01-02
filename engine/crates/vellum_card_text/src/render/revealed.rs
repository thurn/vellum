//! A revealed top card put into its player's hand, and a choice of who loses life equal to its
//! mana value, as Caustic Bronco says. A sequence with no such choice is `revealed_then`'s.

use super::Ctx;
use super::filters::Kind;
use crate::CounterKind;
use crate::effect::Condition;
use crate::effect::Recipients;
use crate::effect::{
    Amount, Effect, KeywordEffect, LibraryOrder, LibraryPosition, LibraryRest, Objects, Players,
    PutTo,
};
use crate::filter::Filter;
use crate::{Duration, Modification, PtSigns, Subject, TargetKind};
use vellum_card::CounterEffect;

impl Ctx {
    /// "Draw a card and reveal it. The creature gets +X/+X until end of turn and you lose X life,
    /// where X is that card's mana value", of the equipped creature that attacks. Pact Weapon.
    fn draw_and_reveal_for_x(&self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Draw {
                player: Players::You,
                count: Amount::Fixed(1),
            },
            Effect::Reveal(Objects::Those),
            Effect::WithSavedCount(
                Amount::ManaValue(Objects::Those),
                Effect::Sequence(
                    [
                        Effect::Modify {
                            objects: Objects::TriggeredOn,
                            modifications,
                            duration: Duration::EndOfTurn,
                        },
                        Effect::LoseLife {
                            player: Players::You,
                            amount: Amount::Carried,
                        },
                    ],
                ),
            ),
        ] = effects
        else {
            return None;
        };
        let of_the_host = matches!(self.trigger?.subject, Subject::AttachedTo);
        let raised = [Modification::plus_pt_by(&Amount::Carried, &Amount::Carried)];
        (of_the_host && **modifications == raised).then(|| {
            vec![
                "draw a card and reveal it".to_owned(),
                "the creature gets +X/+X until end of turn and you lose X life, where X is that \
                 card's mana value"
                    .to_owned(),
            ]
        })
    }

    /// Reveal the card drawn and remove counters according to its mana value.
    pub(super) fn draw_and_reveal(&self, effects: &[Effect]) -> Option<Vec<String>> {
        if let Some(clauses) = self.draw_and_reveal_for_x(effects) {
            return Some(clauses);
        }
        let [
            Effect::Draw {
                player: Players::You,
                count: Amount::Fixed(1),
            },
            Effect::Reveal(Objects::Those),
            Effect::Counters(CounterEffect::RemoveCounters {
                objects: Objects::This,
                kind: Some(crate::CounterKind::Loyalty),
                count: Amount::ManaValue(Objects::Those),
                up_to: false,
            }),
        ] = effects
        else {
            return None;
        };
        Some(vec![
            "draw a card and reveal it".to_owned(),
            format!(
                "remove a number of loyalty counters equal to that card's mana value from {}",
                self.this
            ),
        ])
    }

    /// The clauses of a sequence in which several players each reveal the top card of their
    /// library, each lose life equal to the mana value of the card another of them revealed, and
    /// each put their own card into their hand, or `None` for any other sequence.
    pub(super) fn revealed_by_each(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Reveal(Objects::LibraryTop {
                players: revealing @ (Players::Target(_) | Players::YouAndTarget(_)),
                count: Amount::Fixed(1),
            }),
            Effect::ForEachPlayer {
                players: losing,
                starting_with_you: false,
                effect:
                    Effect::LoseLife {
                        player: Players::ThatPlayer,
                        amount:
                            Amount::ManaValue(
                                card @ Objects::RevealedBy(Players::EachOther(Players::ThatPlayer)),
                            ),
                    },
            },
            Effect::ReturnToHand(Objects::RevealedBy(returning)),
        ] = effects
        else {
            return None;
        };
        if losing != *revealing || returning != revealing {
            return None;
        }
        let who = self.player(**revealing);
        let card = self.objects(*card);
        if matches!(revealing, Players::YouAndTarget(_)) {
            Some(vec![
                format!("{who} each reveal the top card of your library"),
                format!("you each lose life equal to the mana value of {card}"),
                "you each put the card you revealed into your hand".to_owned(),
            ])
        } else {
            Some(vec![
                format!("{who} each reveal the top card of their library"),
                format!("they each lose life equal to the mana value of {card}"),
                "then they each put the card they revealed into their hand".to_owned(),
            ])
        }
    }

    /// "Reveal the top seven cards of your library. Put all enchantment cards from among them
    /// into your hand and the rest on the bottom of your library in a random order."
    pub(super) fn revealed_and_sorted(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            reveal @ Effect::Reveal(Objects::LibraryTop {
                players: Players::You,
                ..
            }),
            Effect::ReturnToHand(Objects::Matching(Objects::RevealedBy(Players::You), kept)),
            Effect::PutIntoLibrary {
                objects: Objects::Matching(Objects::RevealedBy(Players::You), Filter::Not(&rest)),
                position: LibraryPosition::BottomRandom,
            },
        ] = effects
        else {
            return None;
        };
        if kept != rest {
            return None;
        }
        let mut clauses = self.effect(&reveal);
        let kind = Kind::Card(None);
        let cards = self.noun(kept, kind).plural(kind);
        clauses.push(format!(
            "put all {cards} from among them into your hand and the rest on the bottom of your \
             library in a random order"
        ));
        Some(clauses)
    }

    /// "Reveal cards from the top of your library until you reveal a creature card. [Something about
    /// that card]. Put the revealed cards on the bottom of your library in a random order."
    /// Where the player orders them and the clause between changes the first target, the
    /// passage starts "Choose target creature" and calls it "that creature".
    pub(super) fn revealed_until_then_bottomed(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        if let Some(clauses) = self.revealed_until_then_hand_and_bottomed(effects) {
            return Some(clauses);
        }
        let [
            reveal @ Effect::RevealUntil {
                player: Players::You,
                then: None,
                ..
            },
            about,
            Effect::PutIntoLibrary {
                objects: Objects::RevealedBy(Players::You),
                position:
                    position @ (LibraryPosition::BottomRandom | LibraryPosition::BottomAnyOrder),
            },
        ] = effects
        else {
            return None;
        };
        let ordered = *position == LibraryPosition::BottomAnyOrder;
        let mut clauses = Vec::new();
        if ordered
            && let &Effect::Modify {
                objects: Objects::Target(n),
                ..
            } = about
            && let Some(target) = self.target(n)
        {
            clauses.push(format!("choose {target}"));
            let mut said = vec![false; self.targets.len()];
            if let Some(it) = said.get_mut(n.index()) {
                *it = true;
            }
            self.that_creature.set(said);
        }
        clauses.extend(self.effect(reveal));
        clauses.extend(self.effect(about));
        let put = if ordered {
            "put all cards revealed this way on the bottom of your library in any order"
        } else {
            "put the revealed cards on the bottom of your library in a random order"
        };
        clauses.push(put.to_owned());
        Some(clauses)
    }

    /// "Choose any target. Reveal cards from the top of your library until you reveal a nonland
    /// card. [This] deals damage equal to that card's mana value to that permanent or player. Put
    /// the nonland card into your hand and the rest on the bottom of your library in any order."
    fn revealed_until_then_hand_and_bottomed(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            reveal @ Effect::RevealUntil {
                player: Players::You,
                filter,
                then: None,
            },
            about,
            Effect::ReturnToHand(Objects::Matching(Objects::RevealedBy(Players::You), kept)),
            Effect::PutIntoLibrary {
                objects: Objects::RevealedBy(Players::You),
                position:
                    position @ (LibraryPosition::BottomRandom | LibraryPosition::BottomAnyOrder),
            },
        ] = effects
        else {
            return None;
        };
        if kept != filter {
            return None;
        }
        let mut clauses = Vec::new();
        let any_target = if let &Effect::DealDamage {
            to: Recipients::Both(Players::Target(n), Objects::Target(m)),
            ..
        } = about
            && n == m
            && (self.targets.get(n.index()))
                .is_some_and(|spec| spec.kind == TargetKind::PermanentOrPlayer)
            && let Some(target) = self.target(n)
        {
            clauses.push(format!("choose {target}"));
            true
        } else {
            false
        };
        clauses.extend(self.effect(reveal));
        for mut clause in self.effect(about) {
            if any_target {
                clause = clause.replacen(" to it", " to that permanent or player", 1);
            }
            clauses.push(clause);
        }
        let kind = Kind::Card(None);
        let card = self.noun(*kept, kind).singular(kind);
        let order = if *position == LibraryPosition::BottomAnyOrder {
            "in any order"
        } else {
            "in a random order"
        };
        clauses.push(format!(
            "put the {card} into your hand and the rest on the bottom of your library {order}"
        ));
        Some(clauses)
    }

    /// "Target opponent reveals cards from the top of their library until they reveal a creature
    /// card. [Something about that card]. Then that player puts all cards revealed this way on
    /// the bottom of their library in a random order." The instruction between asks whether the
    /// last card is what the reveal stops at, so that nothing happens in a library with none,
    /// which the printed words leave unsaid (CR 608.2c).
    pub(super) fn target_reveals_until_then_bottomed(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            reveal @ Effect::RevealUntil {
                player: player @ Players::Target(_),
                filter,
                then: None,
            },
            Effect::If {
                condition: Condition::Is(Objects::LastOfThose, stops),
                then: about,
                otherwise: None,
            },
            Effect::PutIntoLibrary {
                objects: Objects::RevealedBy(of),
                position: LibraryPosition::BottomRandom,
            },
        ] = effects
        else {
            return None;
        };
        if stops != filter || *of != player {
            return None;
        }
        let mut clauses = self.effect(reveal);
        clauses.extend(self.effect(about));
        clauses.push(
            "then that player puts all cards revealed this way on the bottom of their library in \
             a random order"
                .to_owned(),
        );
        Some(clauses)
    }

    /// "Exile that card with three time counters on it. If it doesn't have suspend, it gains
    /// suspend. Put the rest of the revealed cards on the bottom of your library in a random
    /// order": the card a reveal-until exiles and suspends (Sibylline Soothsayer).
    pub(super) fn revealed_until_then_suspended(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::RevealUntil {
                player: Players::You,
                filter,
                then: Some(then),
            },
            Effect::AddCounters {
                objects: Objects::LastOfThose,
                kind: CounterKind::Time,
                count: Amount::Fixed(count),
            },
            Effect::Keyword(KeywordEffect::GainSuspend(Objects::Those)),
        ] = effects
        else {
            return None;
        };
        if (then.found, then.rest) != (PutTo::Exile, LibraryRest::Bottom(LibraryOrder::Random)) {
            return None;
        }
        let mut clauses = self.effect(&Effect::RevealUntil {
            player: Players::You,
            filter: *filter,
            then: None,
        });
        clauses.push(format!(
            "exile that card with {} time counters on it",
            super::words::number(*count)
        ));
        clauses.push("if it doesn't have suspend, it gains suspend".to_owned());
        clauses.push(
            "put the rest of the revealed cards on the bottom of your library in a random order"
                .to_owned(),
        );
        Some(clauses)
    }

    /// "Reveal cards from the top of your library until you reveal an artifact card. ... Madcap
    /// Experiment deals damage to you equal to the number of cards revealed this way": the
    /// damage after a reveal-until that moves the cards counts every card revealed.
    pub(super) fn revealed_until_then_damage(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            reveal @ Effect::RevealUntil {
                player: Players::You,
                then: Some(_),
                ..
            },
            Effect::DealDamage {
                to: Recipients::Players(Players::You),
                amount: Amount::ThatMany,
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(reveal);
        clauses.push(format!(
            "{} deals damage to you equal to the number of cards revealed this way",
            self.this_word()
        ));
        Some(clauses)
    }

    /// "Each player reveals the top card of their library. For each nonland card revealed this way,
    /// you investigate. Then each player draws a card": a parley ability whose reward is to
    /// investigate or to create tokens. Phabine creates one for each land card, and then "creatures
    /// you control get +1/+1 until end of turn for each nonland card revealed this way".
    pub(super) fn parleyed(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            reveal @ Effect::Reveal(Objects::LibraryTop {
                players: Players::EachPlayer,
                count: Amount::Fixed(1),
            }),
            rewards @ ..,
            draws @ Effect::Draw {
                player: Players::EachPlayer,
                count: Amount::Fixed(1),
            },
        ] = effects
        else {
            return None;
        };
        let nonland = |count: &Amount| *count == crate::phrases::NONLAND_REVEALED_COUNT;
        let rewarded = match rewards {
            &[
                Effect::CreateTokens {
                    player: Players::You,
                    token,
                    count,
                    arrival,
                },
            ] if nonland(&count) => vec![format!(
                "for each nonland card revealed this way, you create {}",
                self.created_tokens(token, Amount::Fixed(1), arrival)
            )],
            [
                Effect::Keyword(crate::KeywordEffect::InvestigateTimes {
                    player: Players::You,
                    times,
                    ..
                }),
            ] if nonland(times) => {
                vec!["for each nonland card revealed this way, you investigate".to_owned()]
            }
            &[
                Effect::CreateTokens {
                    player: Players::You,
                    token,
                    count,
                    arrival,
                },
                Effect::Modify {
                    objects,
                    modifications:
                        &[
                            Modification::ModifyPtBy {
                                power,
                                toughness,
                                signs: PtSigns::Plus,
                            },
                        ],
                    duration: Duration::EndOfTurn,
                },
            ] if count == crate::phrases::LAND_REVEALED_COUNT
                && nonland(power)
                && nonland(toughness) =>
            {
                vec![
                    format!(
                        "for each land card revealed this way, you create {}",
                        self.created_tokens(token, Amount::Fixed(1), arrival)
                    ),
                    format!(
                        "then {} get +1/+1 until end of turn for each nonland card revealed this way",
                        self.objects(objects)
                    ),
                ]
            }
            _ => return None,
        };
        let mut clauses = self.effect(reveal);
        clauses.extend(rewarded);
        clauses.push(format!("then {}", self.effect(draws).join(". ")));
        Some(clauses)
    }

    /// The clauses of a sequence that reveals the top card of your library, puts it into your
    /// hand, and then has one player or another lose life equal to its mana value, or `None` for
    /// any other sequence.
    pub(super) fn revealed_to_hand(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Reveal(Objects::LibraryTop {
                players: Players::You,
                count: Amount::Fixed(1),
            }),
            Effect::ReturnToHand(Objects::Those),
            rest @ ..,
        ] = effects
        else {
            return None;
        };
        let mut clauses = Vec::new();
        match rest {
            // "You lose life equal to that card's mana value if this creature isn't saddled.
            // Otherwise, each opponent loses that much life."
            [
                Effect::If {
                    condition,
                    then:
                        Effect::LoseLife {
                            player: first,
                            amount: amount @ Amount::ManaValue(Objects::Those),
                        },
                    otherwise:
                        Some(Effect::LoseLife {
                            player: second,
                            amount: other,
                        }),
                },
            ] if amount == other => {
                let condition = self.condition(*condition);
                clauses.push(
                    "reveal the top card of your library and put it into your hand".to_owned(),
                );
                let who = self.player(*first);
                let verb = if *first == Players::You {
                    "lose"
                } else {
                    "loses"
                };
                clauses.push(format!(
                    "{who} {verb} life equal to that card's mana value if {condition}"
                ));
                let otherwise =
                    self.clause(*second, ("lose", "loses"), |_| "that much life".to_owned());
                clauses.push(format!("otherwise, {otherwise}"));
            }
            _ => return None,
        }
        Some(clauses)
    }
}

/// "Each player chooses a card name. Then each player reveals the top card of their library", and
/// what each does with that card if it has the name they chose and if it doesn't.
pub(super) fn named_by_each(effects: &[Effect]) -> Option<Vec<String>> {
    let [
        Effect::ChooseValue {
            player: Players::EachPlayer,
            kind: crate::ChosenKind::CardName,
            among: None,
        },
        Effect::Reveal(Objects::LibraryTop {
            players: Players::EachPlayer,
            count: Amount::Fixed(1),
        }),
        Effect::ReturnToHand(Objects::RevealedAsNamed),
        Effect::PutIntoLibrary {
            objects: Objects::RevealedBy(Players::EachPlayer),
            position: LibraryPosition::Bottom,
        },
    ] = effects
    else {
        return None;
    };
    Some(vec![
        "each player chooses a card name".to_owned(),
        "then each player reveals the top card of their library".to_owned(),
        "if the card a player revealed has the name they chose, that player puts it into their \
         hand"
            .to_owned(),
        "if it doesn't, that player puts it on the bottom of their library".to_owned(),
    ])
}

/// The card `players` revealed ([`crate::Objects::RevealedBy`]):
/// "the card revealed by the other player", and "the card they revealed".
pub(super) const fn by(players: Players) -> &'static str {
    if matches!(players, Players::EachOther(_)) {
        "the card revealed by the other player"
    } else if matches!(players, Players::You) {
        "the card you revealed"
    } else {
        "the card they revealed"
    }
}

impl Ctx {
    /// [`Objects::DrawnThisTurn`]: "the cards in your hand drawn this turn".
    pub(super) fn drawn_this_turn(&mut self, players: Players) -> String {
        let whose = self.possessive(players);
        format!("the cards in {whose} hand drawn this turn")
    }

    /// [`Effect::ExchangeLife`]: "exchange life totals with target opponent".
    pub(super) fn life_exchange(&mut self, with: Players) -> String {
        self.clause(Players::You, ("exchange", "exchanges"), |c| {
            format!("life totals with {}", c.player(with))
        })
    }

    /// [`Effect::ExchangeLifeAndPower`]: "exchange your life total with this creature's power",
    /// and [`Effect::ExchangeLifeAndToughness`] with its toughness.
    pub(super) fn life_and_stat_exchange(
        &mut self,
        player: Players,
        object: Objects,
        stat: &str,
    ) -> String {
        self.clause(Players::You, ("exchange", "exchanges"), |c| {
            let whose = c.possessive(player);
            format!(
                "{whose} life total with {} {stat}",
                c.objects_possessive(object)
            )
        })
    }

    /// [`Effect::ExchangeLifeBetween`]: "two target players exchange life totals".
    pub(super) fn life_exchange_between(&mut self, players: Players) -> String {
        let players = self.player(players);
        format!("{players} exchange life totals")
    }
}

/// A card chosen for its owner's hand, either from a revealed pair or from exile.
pub(super) fn chosen_to_hand(effects: &[Effect]) -> Option<Vec<String>> {
    match effects {
        [
            Effect::Reveal(Objects::LibraryTop {
                players: Players::You,
                count: Amount::Fixed(2),
            }),
            Effect::Choose {
                player: Players::EachOpponent,
                among: Objects::RevealedBy(Players::You),
                optional: false,
                hidden: false,
                prompt: crate::Prompt { most: 1, .. },
            },
            Effect::ReturnToHand(Objects::Those),
            Effect::Exile(Objects::RevealedBy(Players::You)),
            Effect::AddCounters {
                objects: Objects::Those,
                kind,
                count: Amount::Fixed(n),
            },
        ] => {
            let counters = super::arrival::render_counters(*kind, *n);
            Some(vec![
                "reveal the top two cards of your library".to_owned(),
                "an opponent chooses one of them".to_owned(),
                format!("put that card into your hand and exile the other with {counters} on it"),
            ])
        }
        [
            Effect::Choose {
                player: Players::You,
                among:
                    Objects::All {
                        zone: crate::Zone::Exile,
                        filter:
                            Filter::All([Filter::Owned(Players::You), Filter::WithCounter(Some(kind))]),
                    },
                optional: false,
                hidden: false,
                prompt: crate::Prompt { most: 1, .. },
            },
            Effect::ReturnToHand(Objects::Those),
        ] => {
            let counter = super::arrival::render_counters(*kind, 1);
            Some(vec![format!(
                "put a card you own with {counter} on it from exile into your hand"
            )])
        }
        _ => None,
    }
}
