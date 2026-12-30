//! Whole sentences for instructions that a card makes about cards or permanents a player
//! chooses, whose steps read one another: "Exile any number of cards from your hand face down.
//! Put that many cards from the top of your library into your hand."

use super::Ctx;
use super::filters::Kind;
use crate::TargetKind;
use crate::Types;
use crate::continuous::{Duration, Modification};
use crate::effect::{
    Amount, Comparison, Condition, Effect, FaceDownEffect, KeywordEffect, LibraryPosition, Objects,
    Players, PutOnto,
};
use crate::filter::Filter;
use crate::ids::Zone;

const EXILED: Objects = Objects::ExiledThisWay;

impl Ctx {
    /// The sentences of a run of instructions that Oracle text words together.
    pub(super) fn chosen_wordings(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.destroyed_may_reattach(effects)
            .or_else(|| Self::hand_swapped_with_top(effects))
            .or_else(|| self.exiled_for_each_target_to_play(effects))
            .or_else(|| self.their_choice_taken(effects))
            .or_else(|| self.draw_then_another(effects))
            .or_else(|| self.every_commander_onto_battlefield(effects))
    }

    /// "Destroy it. That land's controller may attach this Aura to a land of their choice."
    fn destroyed_may_reattach(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            first @ Effect::Destroy { .. },
            Effect::If {
                then: &Effect::Sequence(attaching),
                otherwise: None,
                ..
            },
        ] = effects
        else {
            return None;
        };
        let &[
            Effect::Choose {
                player,
                among:
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::All(&[filter, Filter::EnchantableByAll(&Objects::This)]),
                    },
                optional: true,
                ..
            },
            Effect::Attach {
                objects: Objects::This,
                to: Objects::Those,
            },
        ] = attaching
        else {
            return None;
        };
        let mut clauses = self.effect(&first);
        let who = self.player(player);
        let host = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
        clauses.push(format!(
            "{who} may attach {} to a {host} of their choice",
            self.this
        ));
        Some(clauses)
    }

    /// Scroll Rack's exchange of any number of cards in hand for as many from the library.
    fn hand_swapped_with_top(effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Choose {
                player: Players::You,
                among:
                    Objects::InZoneOf {
                        zone: Zone::Hand,
                        players: Players::You,
                        filter: Filter::Any,
                    },
                ..
            },
            Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDown(
                Objects::Those,
            ))),
            Effect::ReturnToHand(Objects::LibraryTop {
                players: Players::You,
                count: &Amount::Count(&EXILED),
            }),
            Effect::LookAt {
                player: Players::You,
                cards: EXILED,
            },
            Effect::PutIntoLibrary {
                objects: EXILED,
                position: LibraryPosition::TopAnyOrder,
            },
        ] = effects
        else {
            return None;
        };
        Some(vec![
            "exile any number of cards from your hand face down".to_owned(),
            "put that many cards from the top of your library into your hand".to_owned(),
            "then look at the exiled cards and put them on top of your library in any order"
                .to_owned(),
        ])
    }

    /// "For each of them, exile the top card of your library, then this deals damage equal to
    /// that card's mana value to that permanent or player. You may play the exiled cards until
    /// the end of your next turn."
    fn exiled_for_each_target_to_play(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::ForEachTarget {
                spec,
                effect:
                    Effect::Sequence(
                        [
                            Effect::Exile(Objects::LibraryTop {
                                players: Players::You,
                                count: Amount::Fixed(1),
                            }),
                            Effect::DealDamage {
                                amount: Amount::ManaValue(Objects::Those),
                                ..
                            },
                        ],
                    ),
            },
            Effect::PermitCast {
                player: Players::You,
                cards: EXILED,
                duration: Duration::EndOfYourNextTurn,
                ..
            },
        ] = effects
        else {
            return None;
        };
        let target = self.targets.get(spec.index())?;
        let both = Filter::Types(Types::CREATURE.union(Types::PLANESWALKER));
        if target.kind != TargetKind::PermanentOrPlayer || target.filter != both {
            return None;
        }
        self.mentioned[spec.index()] = true;
        Some(vec![
            "choose any number of target creatures, planeswalkers, and/or players".to_owned(),
            format!(
                "for each of them, exile the top card of your library, then {} deals damage \
                 equal to that card's mana value to that permanent or player",
                self.this
            ),
            "you may play the exiled cards until the end of your next turn".to_owned(),
        ])
    }

    /// "Target opponent chooses a creature they control. You gain control of it."
    fn their_choice_taken(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Choose {
                player: player @ Players::Target(chooser),
                among:
                    Objects::InZoneOf {
                        zone: Zone::Battlefield,
                        players: &Players::Target(whose),
                        filter,
                    },
                optional: false,
                ..
            },
            Effect::Modify {
                objects: Objects::Those,
                modifications: &[Modification::Control],
                duration: Duration::Indefinite,
            },
        ] = effects
        else {
            return None;
        };
        if chooser != whose {
            return None;
        }
        let who = self.player(player);
        let noun = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
        self.plural = false;
        Some(vec![
            format!("{who} chooses a {noun} they control"),
            "you gain control of it".to_owned(),
        ])
    }

    /// "Draw two cards, then draw another card if the sacrificed permanent was a commander."
    fn draw_then_another(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            first @ Effect::Draw {
                player: Players::You,
                ..
            },
            Effect::If {
                condition: Condition::Is(Objects::Sacrificed, Filter::Commander),
                then:
                    Effect::Draw {
                        player: Players::You,
                        count: Amount::Fixed(1),
                    },
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let draw = self.effect(&first).join(", ");
        Some(vec![format!(
            "{draw}, then draw another card if the sacrificed permanent was a commander"
        )])
    }

    /// "Put all commanders from the command zone onto the battlefield under your control", after
    /// the instruction before it.
    fn every_commander_onto_battlefield(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            first,
            Effect::PutOntoBattlefield(&PutOnto {
                objects:
                    Objects::All {
                        zone: Zone::Command,
                        filter: Filter::Commander,
                    },
                under: Some(Players::You),
                ..
            }),
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(&first);
        clauses.push(
            "put all commanders from the command zone onto the battlefield under your control"
                .to_owned(),
        );
        Some(clauses)
    }

    /// "Each player with fewer cards in hand than the player with the most cards in hand draws
    /// cards equal to the difference."
    pub(super) fn catch_up_draws(count: Amount, body: &Effect) -> Option<Vec<String>> {
        const YOUR_HAND: Amount = Amount::Count(&Objects::InZoneOf {
            zone: Zone::Hand,
            players: &Players::You,
            filter: Filter::Any,
        });
        const THEIR_HAND: Amount = Amount::Count(&Objects::InZoneOf {
            zone: Zone::Hand,
            players: &Players::ThatPlayer,
            filter: Filter::Any,
        });
        let Effect::ForEachPlayer {
            players: Players::EachPlayer,
            effect:
                &Effect::Draw {
                    player: Players::ThatPlayer,
                    count: Amount::Difference(&Amount::Carried, &THEIR_HAND),
                },
            ..
        } = *body
        else {
            return None;
        };
        (count == Amount::Most(Players::EachPlayer, &YOUR_HAND)).then(|| {
            vec![
                "each player with fewer cards in hand than the player with the most cards in \
                 hand draws cards equal to the difference"
                    .to_owned(),
            ]
        })
    }

    /// "Until end of turn, any number of target lands you control become 1/1 Elemental
    /// creatures with vigilance. They're still lands."
    pub(super) fn targeted_lands_become_creatures(
        &mut self,
        objects: Objects,
        modifications: &[Modification],
        duration: Duration,
    ) -> Option<Vec<String>> {
        let Objects::Target(spec) = objects else {
            return None;
        };
        let &[
            Modification::AddTypes(Types::CREATURE),
            Modification::AddSubtypeWord(subtype),
            Modification::SetBasePt(&Amount::Fixed(power), &Amount::Fixed(toughness)),
            Modification::AddKeywords(keywords),
        ] = modifications
        else {
            return None;
        };
        let target = self.targets.get(spec.index())?;
        let lands = matches!(target.filter, Filter::All(parts)
            if parts.contains(&Filter::Types(Types::LAND)));
        if duration != Duration::EndOfTurn || !lands || !self.target_is_plural(spec) {
            return None;
        }
        let who = self.objects(objects);
        let keywords = super::words::list(&super::words::keywords(keywords), "and");
        self.plural = true;
        Some(vec![
            format!(
                "until end of turn, {who} become {power}/{toughness} {} creatures with \
                 {keywords}",
                subtype.read(&self.words).name()
            ),
            "they're still lands".to_owned(),
        ])
    }

    /// "Each other creature you control becomes a copy of that creature", of a creature an
    /// earlier instruction chose. A target is not one: this sentence would leave out the
    /// words that target it, as in "Choose target artifact you control".
    pub(super) fn each_other_becomes_copy(
        &mut self,
        objects: Objects,
        of: Objects,
        duration: Duration,
    ) -> Option<String> {
        let Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All([rest @ .., last]),
        } = objects
        else {
            return None;
        };
        let Filter::Not(&Filter::OneOf(&chosen)) = *last else {
            return None;
        };
        if chosen != of || matches!(of, Objects::Target(_)) || duration != Duration::EndOfTurn {
            return None;
        }
        // "That creature" needs one already named: a target nothing has said yet is named
        // here, by the general wording.
        if let Objects::Target(n) = of
            && self.mentioned.get(n.index()) != Some(&true)
        {
            return None;
        }
        let noun = self
            .noun(Filter::All(rest), Kind::Permanent)
            .singular(Kind::Permanent);
        self.plural = false;
        Some(format!(
            "each other {noun} becomes a copy of that creature until end of turn"
        ))
    }

    /// "Each player who controls the fewest creatures".
    pub(super) fn players_with_the_fewest(
        &mut self,
        players: Players,
        condition: Condition,
    ) -> Option<String> {
        let Condition::Compare(
            mine,
            Comparison::AtMost,
            Amount::Fewest(Players::EachPlayer, theirs),
        ) = condition
        else {
            return None;
        };
        let Amount::Count(&Objects::InZoneOf {
            zone: Zone::Battlefield,
            players: Players::You,
            filter,
        }) = mine
        else {
            return None;
        };
        if players != Players::EachPlayer || *theirs != mine {
            return None;
        }
        let noun = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        Some(format!("each player who controls the fewest {noun}"))
    }
}
