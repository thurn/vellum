//! A permanent that becomes a copy of a card its ability chose or exiled as it resolved.

use super::super::super::Ctx;
use super::super::super::filters::Kind;
use super::super::super::while_attached::kept_by;
use crate::Zone;
use crate::continuous::Duration;
use crate::effect::{Condition, Effect, Objects, Players};

impl Ctx {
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
}
