//! A permanent that becomes a copy of a card its ability chose or exiled as it resolved, and
//! copies of such a card that a player may cast.

use super::super::super::Ctx;
use super::super::super::filters::Kind;
use super::super::super::while_attached::kept_by;
use super::super::super::words::{duration_suffix, number};
use crate::{ExceptIx, Filter, Types, Zone};
use crate::continuous::Duration;
use crate::effect::{
    Amount, Comparison, Condition, Effect, LibraryPosition, Objects, PickLimit, Players, Stop,
};

impl Ctx {
    /// "Exile the top ten cards of your library. Choose an instant or sorcery card exiled this way
    /// and copy it three times. You may cast the copies without paying their mana costs": the
    /// choice of the card, and an offer to cast a copy of it for each of the times.
    pub(super) fn copies_of_card_chosen(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            before @ ..,
            Effect::ChooseCards {
                player: Players::You,
                among: Objects::Matching(Objects::ExiledThisWay, filter),
                count: Amount::Fixed(1),
                limit: PickLimit::Exactly,
                ..
            },
            Effect::ForEachObject {
                objects: Objects::Those,
                effect:
                    Effect::Repeat {
                        body:
                            Effect::MayCast {
                                player: Players::You,
                                card: Objects::Each,
                                terms,
                                free_below: None,
                                copy: true,
                                any_number: false,
                                instead: None,
                                ..
                            },
                        stop: Stop::Times(Amount::Fixed(times)),
                        ..
                    },
            },
        ] = effects
        else {
            return None;
        };
        if !terms.free {
            return None;
        }
        let mut clauses = if before.is_empty() {
            Vec::new()
        } else {
            self.sequence(before)
        };
        let kind = Kind::Card(None);
        let card = self.noun(*filter, kind).indefinite(kind);
        clauses.push(format!(
            "choose {card} exiled this way and copy it {} times",
            number(*times)
        ));
        clauses.push("you may cast the copies without paying their mana costs".to_owned());
        Some(clauses)
    }

    /// "If two or more cards are exiled this way, choose one of them at random and copy it. You may
    /// cast the copy without paying its mana cost": the condition names the cards that the choice
    /// is among.
    pub(in crate::render) fn copy_of_one_at_random(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            Condition::Compare(
                Amount::Count(Objects::ExiledThisWay),
                Comparison::AtLeast,
                Amount::Fixed(least),
            ),
            &Effect::Sequence(
                [
                    Effect::ChooseAtRandom(Objects::ExiledThisWay),
                    offer @ Effect::MayCast {
                        card: Objects::Those,
                        copy: true,
                        ..
                    },
                ],
            ),
            None,
        ) = (condition, then, otherwise)
        else {
            return None;
        };
        self.plural = false;
        // The offer says first that the card is copied, which the choice says here.
        let offered = self.effect(offer).into_iter().skip(1);
        let chosen = format!(
            "if {} or more cards are exiled this way, choose one of them at random and copy it",
            number(least)
        );
        Some(std::iter::once(chosen).chain(offered).collect())
    }

    /// "For as long as this Equipment remains attached to it, that creature becomes a copy of a
    /// creature card exiled with this Equipment": the choice of the card, which the text says as
    /// what is copied, and the copy effect. Oracle text says how long before what.
    pub(super) fn copy_of_exiled_while_attached(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            Effect::Choose {
                player: Players::You,
                among: among @ Objects::Matching(Objects::ExiledWithThis, _),
                optional: false,
                hidden: false,
                ..
            },
            Effect::BecomeCopy {
                objects,
                of: Objects::Those,
                except: None,
                duration: Duration::WhileAttachedToIt(attachment),
            },
        ] = effects
        else {
            return None;
        };
        let kept = kept_by(*attachment, &self.this);
        let subject = self.objects(objects);
        let card = self.one_of(among);
        self.plural = false;
        Some(vec![format!("{kept}, {subject} becomes a copy of {card}")])
    }

    /// "Put a +1/+1 counter on Lazav. Then you may exile a card from a graveyard. If a creature
    /// card was exiled this way, you may have Lazav become a copy of that card until end of
    /// turn": an optional pick among every graveyard, its exile, and what follows from the kind of
    /// card it was, after any other instructions.
    pub(super) fn copy_of_card_just_exiled(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            before @ ..,
            Effect::Choose {
                player: Players::You,
                among:
                    Objects::CardsIn {
                        players: Players::EachPlayer,
                        zones: [Zone::Graveyard],
                    },
                optional: true,
                hidden: false,
                ..
            },
            Effect::Exile(Objects::Those),
            Effect::If {
                condition: Condition::Is(Objects::Those, filter),
                then:
                    Effect::May {
                        player: Players::You,
                        effect:
                            Effect::BecomeCopy {
                                objects: Objects::This,
                                of: Objects::Those,
                                except: None,
                                duration,
                            },
                    },
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = if before.is_empty() {
            Vec::new()
        } else {
            self.sequence(before)
        };
        let then = if clauses.is_empty() { "" } else { "then " };
        clauses.push(format!("{then}you may exile a card from a graveyard"));
        let card = Kind::Card(None);
        let exiled = self.noun(*filter, card).indefinite(card);
        let this = self.this.clone();
        let lasting = self.duration_after(*duration);
        clauses.push(format!(
            "if {exiled} was exiled this way, you may have {this} become a copy of that \
             card{lasting}"
        ));
        Some(clauses)
    }

    /// "Reveal the top card of your library. If a creature card is revealed this way, you may have
    /// creatures you control other than this creature become copies of that card until end of turn.
    /// You may put that card on the bottom of your library."
    pub(super) fn copies_of_card_just_revealed(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            reveal @ Effect::Reveal(_),
            Effect::If {
                condition: Condition::Is(Objects::Those, revealed),
                then:
                    Effect::May {
                        player: Players::You,
                        effect:
                            Effect::BecomeCopy {
                                objects:
                                    Objects::Other(Objects::All {
                                        zone: Zone::Battlefield,
                                        filter,
                                    }),
                                of: Objects::Those,
                                except: None,
                                duration,
                            },
                    },
                otherwise: None,
            },
            Effect::May {
                player: Players::You,
                effect:
                    Effect::PutIntoLibrary {
                        objects: Objects::RevealedBy(Players::You),
                        position: LibraryPosition::Bottom,
                    },
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(reveal);
        let card = Kind::Card(None);
        let revealed = self.noun(*revealed, card).indefinite(card);
        let others = self
            .noun(*filter, Kind::Permanent)
            .every(Kind::Permanent, true);
        let lasting = self.duration_after(*duration);
        clauses.push(format!(
            "if {revealed} is revealed this way, you may have {others} other than {} become \
             copies of that card{lasting}",
            self.this
        ));
        clauses.push("you may put that card on the bottom of your library".to_owned());
        Some(clauses)
    }

    /// "Choose target creature you control. Each other creature becomes a copy of that creature
    /// until end of turn, except it isn't legendary": every creature but the target copies it,
    /// with an exception.
    pub(in crate::render) fn others_become_copies(
        &mut self,
        objects: Objects,
        of: Objects,
        except: Option<ExceptIx>,
        duration: Duration,
    ) -> Option<Vec<String>> {
        let Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[others, Filter::Not(&Filter::OneOf(&chosen))]),
        } = objects
        else {
            return None;
        };
        let (Objects::Target(spec), Some(except)) = (of, except) else {
            return None;
        };
        if chosen != of || others != Filter::Types(Types::CREATURE) {
            return None;
        }
        let spec = *self.targets.get(spec.index())?;
        let changes = self.face?.excepts.get(except.index())?.0;
        let excepted = self.exception_clauses(changes, false).join(" and ");
        let phrase = self.target_phrase(spec);
        self.mentioned.iter_mut().for_each(|said| *said = true);
        let noun = (self.noun(others, Kind::Permanent)).singular(Kind::Permanent);
        let duration = duration_suffix(duration, &self.this);
        Some(vec![
            format!("choose {phrase}"),
            format!("each other {noun} becomes a copy of that {noun}{duration}, except {excepted}"),
        ])
    }
}
