//! Clauses written from a choice and the instruction that acts on the chosen object: a card
//! chosen at random and returned, a card chosen from a hand and exiled, and a permanent each
//! player chooses and sacrifices.

use super::super::Ctx;
use crate::effect::{Amount, Condition, Effect, Objects, Players};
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

    /// "Look at the top card of your library. If it's a land card, you may reveal it and put
    /// it into your hand. If you don't put the card into your hand, you may put it into your
    /// graveyard."
    pub(super) fn look_then_may_take(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            look @ Effect::LookAt {
                player: Players::You,
                cards:
                    Objects::LibraryTop {
                        players: Players::You,
                        count: Amount::Fixed(1),
                    },
            },
            Effect::Choose {
                player: Players::You,
                among: Objects::Matching(Objects::Those, filter),
                optional: true,
                ..
            },
            Effect::Reveal(Objects::Those),
            Effect::ReturnToHand(Objects::Those),
            Effect::If {
                condition: Condition::Not(Condition::Did),
                then:
                    Effect::May {
                        player: Players::You,
                        effect:
                            Effect::PutIntoGraveyard(Objects::LibraryTop {
                                players: Players::You,
                                count: Amount::Fixed(1),
                            }),
                    },
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(look);
        let kind = super::super::filters::Kind::Card(None);
        let card = self.noun(*filter, kind).indefinite(kind);
        clauses.push(format!(
            "if it's {card}, you may reveal it and put it into your hand"
        ));
        clauses.push(
            "if you don't put the card into your hand, you may put it into your graveyard"
                .to_owned(),
        );
        Some(clauses)
    }

    /// "Destroy all creatures and enchantments. Draw a card for each permanent destroyed
    /// this way": "that many" right after the destruction counts what it destroyed.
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
                count: Amount::ThatMany,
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
            .or_else(|| self.draw_if_or_else(effects))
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

    /// "Discard up to two cards, then draw that many cards": up to a number allows none, which
    /// the text leaves to "up to".
    pub(super) fn discard_up_to_then_draw(
        &mut self,
        discard: &Effect,
        draw: &Effect,
    ) -> Option<String> {
        let (
            &Effect::DiscardUpTo {
                player: Players::You,
                count,
            },
            &Effect::Draw {
                player: Players::You,
                count: Amount::ThatMany,
            },
        ) = (discard, draw)
        else {
            return None;
        };
        if count == Amount::Fixed(u8::MAX) || count == Amount::Fixed(1) {
            return None;
        }
        self.discarded = Some(true);
        self.those_named = None;
        self.plural = true;
        let count = self.count_of(count, "card", "cards");
        Some(format!("discard up to {count}, then draw that many cards"))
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
