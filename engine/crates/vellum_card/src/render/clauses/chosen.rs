//! Clauses written from a choice and the instruction that acts on the chosen object: a card
//! chosen at random and returned, a card chosen from a hand and exiled, and a permanent each
//! player chooses and sacrifices.

use super::super::Ctx;
use crate::effect::{Amount, Effect, Objects, Players};
use crate::filter::Filter;

impl Ctx {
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
            || onto.counters.is_some()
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
            self.exiled_at_random = true;
            self.discarded = None;
            self.those_named = None;
            self.plural = false;
            return Some(self.clause(Players::You, ("exile", "exiles"), |c| {
                let kind = super::super::filters::Kind::Card(None);
                let card = c.noun(filter, kind).indefinite(kind);
                let from = c.possessive(*players);
                format!(
                    "{card} from {from} {} at random",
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

    /// A player chooses a card from their own hand to exile.
    pub(super) fn chosen_exile(&mut self, choose: &Effect, exile: &Effect) -> Option<String> {
        let Effect::Choose {
            player,
            among:
                Objects::InZoneOf {
                    zone: crate::Zone::Hand,
                    players,
                    filter,
                },
            optional,
            hidden: false,
            ..
        } = choose
        else {
            return None;
        };
        if player != *players
            || !matches!(
                exile,
                Effect::Exile(Objects::Those) | Effect::ExileLinked(Objects::Those)
            )
        {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        self.may |= optional;
        Some(self.clause(*player, ("exile", "exiles"), |ctx| {
            let kind = super::super::filters::Kind::Card(Some(crate::Zone::Hand));
            let card = ctx.noun(*filter, kind).indefinite(kind);
            format!("{card} from {} hand", ctx.possessive(*player))
        }))
    }

    /// "Each opponent chooses a creature they control and exiles it": each chooses in turn,
    /// and the chosen are then exiled together (CR 101.4).
    pub(super) fn each_chooses_and_exiles(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            choices @ Effect::ForEachPlayer {
                effect:
                    Effect::Choose {
                        player: Players::ThatPlayer,
                        among:
                            Objects::InZoneOf {
                                zone: crate::Zone::Battlefield,
                                players: Players::ThatPlayer,
                                ..
                            },
                        optional: false,
                        ..
                    },
                ..
            },
            Effect::ExileLinked(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(choices);
        clauses.last_mut()?.push_str(" and exiles it");
        Some(clauses)
    }

    /// Each player chooses a permanent or none among those some players control, and all the
    /// chosen permanents are exiled: "Each player chooses up to one creature from among
    /// permanents your opponents control. Exile those permanents."
    pub(super) fn chosen_then_exiled(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::ForEachPlayer {
                players,
                starting_with_you,
                effect:
                    Effect::Choose {
                        player: Players::ThatPlayer,
                        among:
                            Objects::InZoneOf {
                                zone: crate::Zone::Battlefield,
                                players: whose,
                                filter,
                            },
                        optional: true,
                        hidden: false,
                        ..
                    },
            },
            Effect::Exile(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let kind = super::super::filters::Kind::Permanent;
        self.plural = true;
        let mut clauses = vec![
            self.clause(*players, ("choose", "chooses"), |ctx| {
                format!(
                    "up to one {} from among {}",
                    ctx.noun(*filter, kind).singular(kind),
                    ctx.noun(Filter::Whose(whose), kind).plural(kind)
                )
            }),
            "exile those permanents".to_owned(),
        ];
        if *starting_with_you {
            super::prefix(&mut clauses, "starting with you, ");
        }
        Some(clauses)
    }

    /// "Exile up to one noncreature, nonland card from that player's graveyard": you may choose
    /// a card there, and it is exiled.
    pub(super) fn up_to_one_exiled(&mut self, choose: &Effect, exile: &Effect) -> Option<String> {
        let (
            Effect::Choose {
                player: Players::You,
                among:
                    Objects::InZoneOf {
                        zone: zone @ crate::Zone::Graveyard,
                        players,
                        filter,
                    },
                optional: true,
                hidden: false,
                ..
            },
            Effect::Exile(Objects::Those),
        ) = (choose, exile)
        else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        Some(self.clause(Players::You, ("exile", "exiles"), |ctx| {
            let kind = super::super::filters::Kind::Card(None);
            let card = ctx.noun(*filter, kind).singular(kind);
            let from = ctx.possessive(**players);
            let zone = super::super::filters::zone_name(*zone);
            format!("up to one {card} from {from} {zone}")
        }))
    }

    /// "Target opponent exiles a nontoken creature they control, then they exile a nonland card
    /// from their graveyard": a player chooses and exiles one object of theirs, then another
    /// (Azula, Cunning Usurper).
    pub(super) fn exiles_in_turn(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [choose, exile, then_choose, then_exile] = effects else {
            return None;
        };
        let (player, first) = Self::own_exile(choose, exile)?;
        let (same, second) = Self::own_exile(then_choose, then_exile)?;
        if player != same {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        let clause = self.clause(player, ("exile", "exiles"), |ctx| {
            let (first, second) = (ctx.one_of_theirs(first), ctx.one_of_theirs(second));
            format!("{first}, then they exile {second}")
        });
        Some(vec![clause])
    }

    /// The player who chooses one object of their own to exile, and what they choose among.
    fn own_exile(choose: &Effect, exile: &Effect) -> Option<(Players, Objects)> {
        let &Effect::Choose {
            player,
            among: among @ Objects::InZoneOf { players, .. },
            optional: false,
            hidden: false,
            ..
        } = choose
        else {
            return None;
        };
        (player == *players
            && matches!(
                exile,
                Effect::Exile(Objects::Those) | Effect::ExileLinked(Objects::Those)
            ))
        .then_some((player, among))
    }

    /// "A nontoken creature they control", "a nonland card from their graveyard".
    fn one_of_theirs(&mut self, among: Objects) -> String {
        let Objects::InZoneOf { zone, filter, .. } = among else {
            unreachable!("the objects of one player");
        };
        let kind = super::super::filters::Kind::of_zone(zone);
        let one = self.noun(filter, kind).indefinite(kind);
        if zone == crate::Zone::Battlefield {
            format!("{one} they control")
        } else {
            format!(
                "{one} from their {}",
                super::super::filters::zone_name(zone)
            )
        }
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
}
