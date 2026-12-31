//! Clauses written from a choice and the instruction that acts on the chosen object: a card
//! chosen at random and returned, a card chosen from a hand and exiled, and a permanent each
//! player chooses and sacrifices.

use super::super::Ctx;
use super::super::filters::Kind;
use crate::Zone;
use crate::effect::{Amount, Condition, Effect, Objects, Players};
use crate::filter::Filter;

impl Ctx {
    /// A whole sequence that chooses objects and then acts on those chosen.
    pub(super) fn chosen_and_acted_on(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.chosen_then_exiled(effects)
            .or_else(|| self.each_chooses_and_exiles(effects))
            .or_else(|| self.any_number_of_counters(effects))
            .or_else(|| self.draw_and_put_up_to(effects))
            .or_else(|| self.exiled_together_and_returned(effects))
            .or_else(|| self.chosen_turned_up(effects))
            .or_else(|| self.drawn_then_one_discarded(effects))
    }

    /// "Draw two cards, then discard one of them": the choice is among the cards just drawn.
    fn drawn_then_one_discarded(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            draw @ Effect::Draw {
                player: Players::You,
                ..
            },
            Effect::Choose {
                player: Players::You,
                among: Objects::Those,
                optional: false,
                ..
            },
            Effect::DiscardCards(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let drawn = crate::render::words::list(&self.effect(draw), "and");
        Some(vec![format!("{drawn}, then discard one of them")])
    }

    /// "You may turn a creature you control face up": a choice among the face-down ones, which
    /// the text leaves unsaid, and the instruction that turns up the one chosen.
    fn chosen_turned_up(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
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
                ..
            },
            Effect::TurnFaceUp(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let mut noun = self.noun(*filter, Kind::Permanent);
        noun.leave_unsaid("face-down");
        let chosen = noun.indefinite(Kind::Permanent);
        self.plural = false;
        Some(vec![format!("you may turn {chosen} face up")])
    }

    /// "Shuffle your library, then mill four cards": a shuffle of your own library names it
    /// when a mill of that library follows.
    pub(super) fn shuffle_then_mill(&mut self, shuffle: &Effect, mill: &Effect) -> Option<String> {
        let (
            Effect::Shuffle {
                player: Players::You,
            },
            Effect::Mill {
                player: Players::You,
                ..
            },
        ) = (shuffle, mill)
        else {
            return None;
        };
        let milled = self.effect(mill).join(", then ");
        self.milled_this_way = true;
        Some(format!("shuffle your library, then {milled}"))
    }

    /// "Put each creature card milled this way onto the battlefield", after a mill.
    pub(super) fn put_each_milled(&mut self, effect: &Effect) -> Option<String> {
        let Effect::PutOntoBattlefield(onto) = effect else {
            return None;
        };
        let Objects::Matching(&Objects::Those, filter) = onto.objects else {
            return None;
        };
        if onto.tapped
            || onto.attacking.is_some()
            || !onto.counters.is_empty()
            || !onto.changed.is_empty()
            || !matches!(onto.under, None | Some(Players::You))
        {
            return None;
        }
        self.milled_this_way = false;
        self.carried_milled = true;
        self.plural = true;
        let kind = super::super::filters::Kind::Card(None);
        let card = self.noun(filter, kind).singular(kind);
        Some(format!(
            "put each {card} milled this way onto the battlefield"
        ))
    }

    /// "Put a +1/+1 counter on a creature you control" and "they put a rope counter on a creature
    /// they control", of a choice among permanents and the counter put on the one chosen.
    pub(super) fn chosen_then_countered(
        &mut self,
        choose: &Effect,
        add: &Effect,
    ) -> Option<String> {
        let (
            &Effect::Choose {
                player: player @ (Players::You | Players::ThatPlayer),
                among,
                optional: false,
                hidden: false,
                prompt,
            },
            &Effect::AddCounters {
                objects: Objects::Those,
                kind,
                count,
            },
        ) = (choose, add)
        else {
            return None;
        };
        let theirs = match (player, among) {
            (
                Players::You,
                Objects::All {
                    zone: crate::Zone::Battlefield,
                    ..
                },
            ) => false,
            (
                Players::ThatPlayer,
                Objects::InZoneOf {
                    zone: crate::Zone::Battlefield,
                    players: Players::ThatPlayer,
                    ..
                },
            ) => true,
            _ => return None,
        };
        if prompt.most != 1 {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        // "Choose an Attraction you control that doesn't have a midway counter on it. Put a midway
        // counter on it."
        if let (Players::You, Objects::All { filter, .. }, Amount::Fixed(1)) =
            (player, among, count)
            && let Filter::All([.., Filter::Not(Filter::WithCounter(Some(lacks)))]) = filter
            && *lacks == kind
        {
            let permanent = super::super::filters::Kind::Permanent;
            let counter = crate::render::words::with_article(&format!("{} counter", kind.name()));
            let chosen = (self.noun(filter, permanent).indefinite(permanent)).replace(
                &format!("with no {} counters on it", kind.name()),
                &format!("that doesn't have {counter} on it"),
            );
            return Some(format!("choose {chosen}. Put {counter} on it"));
        }
        Some(self.clause(player, ("put", "puts"), |c| {
            let permanent = super::super::filters::Kind::Permanent;
            let filter = match among {
                Objects::All { filter, .. } | Objects::InZoneOf { filter, .. } => filter,
                _ => crate::filter::Filter::Any,
            };
            let theirs = if theirs { " they control" } else { "" };
            let chosen = c.noun(filter, permanent).indefinite(permanent) + theirs;
            let name = kind.name();
            let counters = c.count_of(
                count,
                &format!("{name} counter"),
                &format!("{name} counters"),
            );
            format!("{counters} on {chosen}")
        }))
    }

    /// "Create a token that's a copy of a permanent you control", of a choice among permanents
    /// and a copy of the one chosen.
    pub(super) fn chosen_then_copied(&mut self, choose: &Effect, copy: &Effect) -> Option<String> {
        let (
            &Effect::Choose {
                player: Players::You,
                among:
                    Objects::All {
                        zone: crate::Zone::Battlefield,
                        filter,
                    },
                optional: false,
                hidden: false,
                prompt,
            },
            &Effect::CreateCopies {
                player: Players::You,
                of: Objects::Those,
                count: Amount::Fixed(1),
                except: None,
                arrival,
            },
        ) = (choose, copy)
        else {
            return None;
        };
        if prompt.most != 1 || *arrival != crate::effect::Arrival::NONE {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        let permanent = super::super::filters::Kind::Permanent;
        let chosen = self.noun(filter, permanent).indefinite(permanent);
        Some(format!("create a token that's a copy of {chosen}"))
    }

    /// "Put a stun counter on one of them", of a choice among the targets and the counter put
    /// on the one chosen.
    pub(super) fn counter_on_one_of_targets(
        &mut self,
        choose: &Effect,
        add: &Effect,
    ) -> Option<String> {
        let (
            &Effect::Choose {
                player: Players::You,
                among: Objects::Target(spec),
                optional: false,
                ..
            },
            &Effect::AddCounters {
                objects: Objects::Those,
                kind,
                count: Amount::Fixed(1),
            },
        ) = (choose, add)
        else {
            return None;
        };
        if !self.target_is_plural(spec) {
            return None;
        }
        let counter = super::super::words::with_article(&format!("{} counter", kind.name()));
        Some(format!("put {counter} on one of them"))
    }

    /// A card chosen at random from a zone and returned to its owner's hand.
    pub(super) fn chosen_at_random(&mut self, choose: &Effect, next: &Effect) -> Option<String> {
        let &Effect::ChooseAtRandom(Objects::InZoneOf {
            zone,
            players,
            filter,
        }) = choose
        else {
            return None;
        };
        if matches!(next, Effect::Exile(Objects::Those)) {
            self.discarded = None;
            self.those_named = None;
            self.plural = false;
            return Some(self.clause(Players::You, ("exile", "exiles"), |c| {
                let kind = super::super::filters::Kind::Card(None);
                let card = c.noun(filter, kind).indefinite(kind);
                let from = c.possessive(*players);
                format!(
                    "{card} at random from {from} {}",
                    super::super::filters::zone_name(zone)
                )
            }));
        }
        let &Effect::ReturnToHand(Objects::Those) = next else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        Some(self.clause(Players::You, ("return", "returns"), |c| {
            let kind = super::super::filters::Kind::Card(None);
            let card = c.noun(filter, kind).indefinite(kind);
            let from = c.possessive(*players);
            let to = if *players == Players::You {
                "your hand"
            } else {
                "its owner's hand"
            };
            format!(
                "{card} at random from {from} {} to {to}",
                super::super::filters::zone_name(zone)
            )
        }))
    }

    /// "Put five cards from your graveyard on top of your library in any order": the choice
    /// and the move are one instruction.
    pub(super) fn chosen_put_on_top(&mut self, choose: &Effect, put: &Effect) -> Option<String> {
        let (
            &Effect::ChooseCards {
                player: Players::You,
                among:
                    Objects::InZoneOf {
                        zone: crate::Zone::Graveyard,
                        players: &Players::You,
                        filter: crate::Filter::Any,
                    },
                count,
                ..
            },
            &Effect::PutIntoLibrary {
                objects: Objects::Those,
                position: crate::LibraryPosition::TopAnyOrder,
            },
        ) = (choose, put)
        else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = true;
        Some(self.clause(Players::You, ("put", "puts"), |c| {
            let cards = c.count_of(count, "card", "cards");
            format!("{cards} from your graveyard on top of your library in any order")
        }))
    }

    /// "Target opponent exiles a creature they control and their graveyard": the player
    /// chooses the creature as they carry out the exile.
    pub(super) fn chosen_and_graveyard_exiled(
        &mut self,
        choose: &Effect,
        exile: &Effect,
    ) -> Option<String> {
        let (
            &Effect::Choose {
                player,
                among:
                    Objects::InZoneOf {
                        zone: crate::Zone::Battlefield,
                        players,
                        filter,
                    },
                optional: false,
                hidden: false,
                prompt,
            },
            &Effect::Exile(Objects::And(
                &Objects::Those,
                &Objects::InZoneOf {
                    zone: crate::Zone::Graveyard,
                    players: owner,
                    filter: crate::Filter::Any,
                },
            )),
        ) = (choose, exile)
        else {
            return None;
        };
        if player == Players::You || player != *players || player != *owner || prompt.most != 1 {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = true;
        Some(self.clause(player, ("exile", "exiles"), |c| {
            let kind = super::super::filters::Kind::Permanent;
            let creature = c.noun(filter, kind).indefinite(kind);
            format!("{creature} they control and their graveyard")
        }))
    }

    /// "Destroy all creatures and enchantments. Draw a card for each permanent destroyed
    /// this way", of the permanents the destruction just before destroyed.
    pub(super) fn drawn_for_destroyed(
        &mut self,
        previous: Option<&Effect>,
        draw: &Effect,
    ) -> Option<String> {
        use crate::characteristics::Types;
        let (
            Some(&Effect::Destroy {
                objects:
                    Objects::All {
                        filter: Filter::Types(types),
                        ..
                    },
                ..
            }),
            &Effect::Draw {
                player: Players::You,
                count: Amount::DestroyedThisWay,
            },
        ) = (previous, draw)
        else {
            return None;
        };
        let noun = match types {
            Types::CREATURE => "creature",
            Types::ARTIFACT => "artifact",
            Types::ENCHANTMENT => "enchantment",
            Types::LAND => "land",
            // Permanents of any of several types.
            _ => "permanent",
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = true;
        Some(self.clause(Players::You, ("draw", "draws"), |_| {
            format!("a card for each {noun} destroyed this way")
        }))
    }

    /// A run whose last instruction is "if you don't ... this way".
    pub(super) fn if_you_did_not(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.look_then_may_take(effects)
            .or_else(|| self.look_then_may_put(effects))
            .or_else(|| self.draw_if_or_else(effects))
            .or_else(|| self.take_one_or_else(effects))
            .or_else(|| self.unpaid_tap_out(effects))
    }

    /// "Put a land card from among them into your hand. If you can't, create a Treasure
    /// token." The choice is not optional, so a player who chose nothing couldn't (CR 609.3).
    fn take_one_or_else(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            first @ ..,
            choose @ Effect::Choose {
                optional: false, ..
            },
            act @ Effect::ReturnToHand(Objects::Those),
            Effect::If {
                condition: Condition::Not(Condition::Did),
                then,
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let mut taken: Vec<Effect> = first.to_vec();
        taken.extend([*choose, *act]);
        let mut clauses = self.sequence(&taken);
        let mut otherwise = self.effect(then);
        super::prefix(&mut otherwise, "if you can't, ");
        clauses.extend(otherwise);
        Some(clauses)
    }

    /// "Draw a card if [condition]. If you don't draw a card this way, [instruction]."
    pub(super) fn draw_if_or_else(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::If {
                condition,
                then:
                    draw @ Effect::Draw {
                        player: Players::You,
                        count: Amount::Fixed(1),
                    },
                otherwise: None,
            },
            Effect::If {
                condition: Condition::Not(Condition::Did),
                then,
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let condition = self.condition(*condition);
        let draw = self.effect(draw).join(" ");
        let mut clauses = vec![format!("{draw} if {condition}")];
        let mut otherwise = self.effect(then);
        super::prefix(&mut otherwise, "if you don't draw a card this way, ");
        clauses.extend(otherwise);
        Some(clauses)
    }

    /// A player chooses a permanent they control, then sacrifices the chosen permanent.
    pub(super) fn chosen_sacrifice(&mut self, effects: &[Effect]) -> Option<String> {
        let [
            Effect::ForEachPlayer {
                players,
                starting_with_you: false,
                effect:
                    Effect::Choose {
                        player: Players::ThatPlayer,
                        among:
                            Objects::InZoneOf {
                                zone: crate::Zone::Battlefield,
                                players: Players::ThatPlayer,
                                filter,
                            },
                        optional: false,
                        hidden: false,
                        ..
                    },
            },
            Effect::Sacrifice(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let kind = super::super::filters::Kind::Permanent;
        self.plural = true;
        Some(self.clause(*players, ("sacrifice", "sacrifices"), |ctx| {
            format!(
                "{} of their choice",
                ctx.noun(*filter, kind).indefinite(kind)
            )
        }))
    }

    /// An instruction about a choice made earlier in the ability: the delayed ability that carries
    /// the object the instruction before left out ([`Ctx::others_but_chosen`]), or a draw for each
    /// card type among the cards several players chose to discard.
    pub(in crate::render) fn after_choosing(
        &mut self,
        previous: Option<&Effect>,
        effect: &Effect,
    ) -> Option<Vec<String>> {
        if let Effect::Delay {
            ability,
            object: Some(Objects::ExceptThose(&Objects::Other(&Objects::All { zone, filter }))),
            ..
        } = *effect
        {
            let kind = Kind::of_zone(zone);
            let chosen = format!("the chosen {}", self.noun(filter, kind).singular(kind));
            let saved = self.carried_left_out.replace(chosen);
            let clauses = self.delay(ability, None, None);
            self.carried_left_out = saved;
            return Some(clauses);
        }
        if let (Some(Effect::Discard { .. }), Effect::Draw { player, count }) = (previous, effect)
            && *count == Amount::CardTypesAmong(&Objects::Those)
        {
            // The players who discarded are not the one who draws, so the text says who does.
            self.state_you = true;
            let draw = self.clause(*player, ("draw", "draws"), |_| {
                "a card for each card type among cards discarded this way".to_owned()
            });
            self.state_you = false;
            return Some(vec![draw]);
        }
        None
    }

    /// "Creatures other than [this] and the chosen creature": every object that passes `filter` but
    /// the one the ability is on and the one just chosen.
    pub(in crate::render) fn others_but_chosen(&mut self, zone: Zone, filter: Filter) -> String {
        let kind = Kind::of_zone(zone);
        let noun = self.noun(filter, kind);
        let (all, one) = (noun.plural(kind), noun.singular(kind));
        format!("{all} other than {} and the chosen {one}", self.this)
    }

    /// The object a delayed trigger waits on: "that creature", or "the chosen creature" where the
    /// instruction before it left that creature out.
    pub(in crate::render) fn carried_subject(&mut self, filter: Filter) -> String {
        if let Some(chosen) = &self.carried_left_out {
            return chosen.clone();
        }
        let noun = self.noun(filter, Kind::Permanent);
        format!("that {}", noun.singular(Kind::Permanent))
    }

    /// "Each player sacrifices all other creatures they control."
    pub(in crate::render) fn each_sacrifices_others(&mut self, filter: Filter) -> String {
        let kind = Kind::Permanent;
        let noun = self.noun(filter, kind).plural(kind);
        format!("each player sacrifices all other {noun} they control")
    }

    /// "Each player returns all creature cards from their graveyard that weren't put there
    /// this way to the battlefield."
    pub(in crate::render) fn each_returns_the_rest(&mut self, filter: Filter) -> String {
        let kind = Kind::Card(None);
        let noun = self.noun(filter, kind).plural(kind);
        format!(
            "each player returns all {noun} from their graveyard that weren't put there this \
             way to the battlefield"
        )
    }
}

/// "Exile it from their graveyard with a stash counter on it", of the card a player discarded
/// if it is still in the graveyard, and the counter put on it.
pub(super) fn exiled_from_graveyard_with_counter(exile: &Effect, add: &Effect) -> Option<String> {
    let (
        &Effect::Exile(Objects::Matching(
            Objects::TriggeredOn,
            Filter::InZone(crate::Zone::Graveyard),
        )),
        &Effect::AddCounters {
            objects: Objects::Those,
            kind,
            count: Amount::Fixed(1),
        },
    ) = (exile, add)
    else {
        return None;
    };
    let counter = super::super::words::with_article(&format!("{} counter", kind.name()));
    Some(format!(
        "exile it from their graveyard with {counter} on it"
    ))
}
