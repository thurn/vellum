//! The wording of act triggers ([`TriggerEvent::Acts`](crate::TriggerEvent::Acts)):
//! "whenever you scry", "whenever an opponent searches their library", "whenever this
//! creature crews a Vehicle", "whenever day becomes night or night becomes day".

use super::Ctx;
use super::filters::Kind;
use super::words::{list, with_article};
use crate::filter::Filter;
use crate::trigger::{Act, Acts, Subject, Trigger, TriggerEvent};
use crate::{Objects, Players};

impl Ctx {
    /// "Whenever [who] [acts]" for a player's acts, given the player as the trigger names
    /// them (`who`) and whether that is in the third person; the subject and its verb for a
    /// permanent's acts; "whenever day becomes night or night becomes day".
    pub(super) fn acts_trigger_text(
        &mut self,
        trigger: &Trigger,
        acts: Acts,
        who: &str,
        third: bool,
    ) -> String {
        if acts.is_only(Act::CountersSpell) {
            // The player controls what counters, and performs no verb: "whenever a spell or
            // ability you control counters a spell".
            let control = if third { "controls" } else { "control" };
            return format!("whenever a spell or ability {who} {control} counters a spell");
        }
        if acts.is_only(Act::HasCastSpellCountered) {
            // "Whenever a spell you've cast is countered".
            let have = if third {
                format!("{who} has")
            } else {
                format!("{who}'ve")
            };
            return format!("whenever a spell {have} cast is countered");
        }
        if acts.is_only(Act::ShuffleLibraryByOwnEffect) {
            return own_shuffle_trigger_text(trigger, who, third);
        }
        if acts.is_only(Act::Milled) {
            return self.mills_trigger_text(trigger, who, third);
        }
        if acts.is_only(Act::ActivatesOutlast) && matches!(trigger.subject, Subject::This) {
            // "Whenever you activate this creature's outlast ability".
            let activate = if third { "activates" } else { "activate" };
            return format!("whenever {who} {activate} {}'s outlast ability", self.this);
        }
        if acts.is_only(Act::PaysEcho) && matches!(trigger.subject, Subject::This) {
            return format!("when {}'s echo cost is paid", self.this);
        }
        // "Whenever an ability of equipped creature is activated, if it isn't a mana ability".
        if acts.is_only(Act::ActivatesAbility)
            && matches!(trigger.subject, Subject::AttachedTo)
            && self.objects(Objects::AttachedTo) == "equipped creature"
        {
            return "whenever an ability of equipped creature is activated, if it isn't a mana \
                    ability"
                .to_owned();
        }
        if acts.is_only(Act::ActivatesWithoutTap) {
            return self.without_tap_trigger_text(trigger, who, third);
        }
        if acts.within(Acts::PLAYERS) {
            // "Whenever you activate an ability that targets a creature or player".
            let aimed = if let Subject::A(Filter::Targets { what, only }) = trigger.subject {
                format!(" that targets {}", self.targeted_by_spell(*what, only))
            } else if acts.has(Act::ActivatesAbility) || acts.has(Act::ActivatesBySacrifice) {
                // "Whenever an opponent activates an ability of an artifact, creature, or land
                // that isn't a mana ability", which a trigger that hears mana abilities leaves out.
                let of = match trigger.subject {
                    // A card in any zone is a source, so its name says nothing of a permanent.
                    subject if subject.is_the_named() => {
                        " of a source with the chosen name".to_owned()
                    }
                    // "Whenever you activate an ability of a card in your graveyard".
                    subject if subject.is_a_graveyard_card() => {
                        let whose = if third { "their" } else { "your" };
                        format!(" of a card in {whose} graveyard")
                    }
                    Subject::A(filter) if filter != Filter::Any => {
                        let of = self.noun(filter, Kind::Permanent);
                        let of_type = if trigger.chosen_type {
                            " of that type"
                        } else {
                            ""
                        };
                        format!(" of {}{of_type}", of.indefinite(Kind::Permanent))
                    }
                    // "Whenever a player activates an ability of enchanted creature".
                    Subject::AttachedTo => format!(" of {}", self.objects(Objects::AttachedTo)),
                    _ => String::new(),
                };
                if acts.has(Act::ActivatesBySacrifice) {
                    format!(
                        "{of} that isn't a mana ability, if one or more permanents were \
                         sacrificed to activate it"
                    )
                // Leori's "an ability of a planeswalker of that type" says nothing of mana.
                } else if acts.has(Act::ActivatesMana)
                    || acts.has(Act::ActivatesManaWithX)
                    || trigger.chosen_type
                {
                    of
                } else {
                    format!("{of} that isn't a mana ability")
                }
            } else if (acts.has(Act::ActivatesLoyalty) || acts.has(Act::ActivatesOutlast))
                && let Subject::A(filter) = trigger.subject
                && filter != Filter::Any
            {
                // "Whenever you activate a loyalty ability of a Chandra planeswalker".
                let of = self.noun(filter, Kind::Permanent);
                format!(" of {}", of.indefinite(Kind::Permanent))
            } else {
                String::new()
            };
            return format!("whenever {who} {}{aimed}", player_acts(acts, third));
        }
        if acts.within(Acts::STICKERS) {
            let kind = (vellum_card::StickerKind::ALL.into_iter())
                .find(|&kind| acts.is_only(Act::places_sticker(kind)));
            return self.sticker_trigger_text(trigger, kind, who, third);
        }
        if acts.has(Act::DayNightChanges) {
            return "whenever day becomes night or night becomes day".to_owned();
        }
        if acts.is_only(Act::Champions)
            && let Subject::A(filter) = trigger.subject
        {
            let championed = self.noun(filter, Kind::Permanent);
            return format!(
                "when {} is championed with {}",
                championed.indefinite(Kind::Permanent),
                self.this
            );
        }
        self.object_trigger_text(trigger)
    }

    /// "Whenever a player activates an artifact's ability without {T} in its activation cost",
    /// "... an ability of enchanted artifact without {T} ..." ([`Act::ActivatesWithoutTap`]).
    fn without_tap_trigger_text(&mut self, trigger: &Trigger, who: &str, third: bool) -> String {
        let ability = if let Subject::A(filter) = trigger.subject {
            let of = self.noun(filter, Kind::Permanent);
            format!("{}'s ability", of.indefinite(Kind::Permanent))
        } else {
            format!("an ability of {}", self.objects(Objects::AttachedTo))
        };
        let activate = if third { "activates" } else { "activate" };
        format!("whenever {who} {activate} {ability} without {{T}} in its activation cost")
    }

    /// "Whenever an opponent mills a nonland card", "whenever one or more nonland cards are
    /// milled", and of one player's "whenever you mill one or more nonland cards".
    fn mills_trigger_text(&mut self, trigger: &Trigger, who: &str, third: bool) -> String {
        let kind = Kind::Card(None);
        let mill = if third { "mills" } else { "mill" };
        match (self.batched_subject(trigger, kind), trigger.subject) {
            (Some(cards), _) if trigger.whose == Players::EachPlayer => {
                format!("whenever {cards} are milled")
            }
            (Some(cards), _) => format!("whenever {who} {mill} {cards}"),
            (None, Subject::A(filter)) => {
                let card = self.noun(filter, kind).indefinite(kind);
                format!("whenever {who} {mill} {card}")
            }
            (None, _) => format!("whenever {who} {mill} a card"),
        }
    }

    /// "You win" after "clash with an opponent", or "you won" of the clash the ability triggered
    /// on, and with `won` false "you lose" and "you didn't win".
    pub(super) fn won_clash(&self, won: bool) -> String {
        let earlier = self.trigger.is_some_and(
            |trigger| matches!(trigger.event, TriggerEvent::Acts(acts) if acts.has(Act::Clashes)),
        );
        match (earlier, won) {
            (false, true) => "you win",
            (false, false) => "you lose",
            (true, true) => "you won",
            (true, false) => "you didn't win",
        }
        .to_owned()
    }

    /// The costs an ability asks for {X} in: "that spell's mana cost", "that ability's activation
    /// cost", or both for one that triggers on either.
    pub(super) fn triggering_costs(&self) -> &'static str {
        let Some(trigger) = self.trigger else {
            return "its activation cost";
        };
        let activates = |t: &Trigger| matches!(t.event, TriggerEvent::Acts(_));
        if casts_or_activates(trigger) {
            "that spell's mana cost or that ability's activation cost"
        } else if activates(trigger) {
            "that ability's activation cost"
        } else {
            "that spell's mana cost"
        }
    }
}

/// Whether `trigger` is "whenever [who] cast [a spell] or activate [an ability]", the spell
/// perhaps from a zone it names and the ability perhaps a mana ability too.
pub(super) fn casts_or_activates(trigger: &Trigger) -> bool {
    matches!(
        trigger.event,
        TriggerEvent::Casts | TriggerEvent::CastsFrom(_)
    ) && trigger.alternative.is_some_and(|other| {
        other.whose == trigger.whose
            && matches!(other.event, TriggerEvent::Acts(acts)
                    if acts.within(Acts::RECORDED_ACTIVATIONS.or(Acts::of(Act::ActivatesMana))))
    })
}

/// Adds `said`, the second event of a delayed [`casts_or_activates`] trigger, to `lead`: "when
/// you next cast an instant or sorcery spell or activate a loyalty ability this turn" is one
/// ability, which says "when you next" and its duration once. False for any other trigger.
pub(super) fn join_next(trigger: &Trigger, lead: &mut String, said: &str) -> bool {
    if trigger.event == TriggerEvent::Enters && said == "when the creature this card haunts dies" {
        lead.push_str(" or the creature it haunts dies");
        return true;
    }
    let rest = said.strip_prefix("when you next ");
    let Some(rest) = rest.filter(|_| casts_or_activates(trigger)) else {
        return false;
    };
    if rest.ends_with(" this turn") && lead.ends_with(" this turn") {
        lead.truncate(lead.len() - " this turn".len());
    }
    lead.push_str(" or ");
    lead.push_str(rest);
    true
}

/// "Whenever [who] expend N" or "whenever [who] expends N", for [`vellum_card::ManaEvent::Expends`].
pub(super) fn expends_trigger_text(n: u8, who: &str, third: bool) -> String {
    let verb = if third { "expends" } else { "expend" };
    format!("whenever {who} {verb} {n}")
}

/// "Whenever [who] casts a spell or activates an ability, if mana from a Treasure was spent to cast
/// it or activate it", for [`vellum_card::ManaEvent::PaidFromSubtype`].
pub(super) fn paid_from_trigger_text(subtype: crate::Subtype, who: &str, third: bool) -> String {
    let (cast, activate) = if third {
        ("casts", "activates")
    } else {
        ("cast", "activate")
    };
    let source = with_article(subtype.name());
    format!(
        "whenever {who} {cast} a spell or {activate} an ability, if mana from {source} was spent \
         to cast it or activate it"
    )
}

/// What a permanent does or has done to it, after the subject: "crews a Vehicle", "saddles a
/// Mount or crews a Vehicle", "becomes crewed". Empty for a player's act, which has no
/// subject.
pub(super) fn act_verb(acts: Acts) -> String {
    let mut verbs = Vec::new();
    if acts.has(Act::Saddles) {
        verbs.push("saddles a Mount");
    }
    if acts.has(Act::Crews) {
        verbs.push("crews a Vehicle");
    }
    if acts.has(Act::BecomesCrewed) {
        verbs.push("becomes crewed");
    }
    if acts.has(Act::BecomesSaddled) {
        verbs.push("becomes saddled");
    }
    if acts.has(Act::Enlists) {
        verbs.push("enlists a creature");
    }
    if acts.has(Act::TapsForTeamwork) {
        verbs.push("becomes tapped to pay a teamwork cost");
    }
    if Acts::EXPLORES.within(acts) {
        verbs.push("explores");
    } else if acts.has(Act::ExploresLand) {
        verbs.push("explores a land card");
    } else if acts.has(Act::ExploresNonland) {
        verbs.push("explores a nonland card");
    }
    if acts.has(Act::Connives) {
        verbs.push("connives");
    }
    verbs.join(" or ")
}

/// What an act trigger's effect calls the object it records: the Vehicle or Mount a creature
/// crewed or saddled ("that Vehicle", "that Mount"), the creature it enlisted, the creature that connived, the ability a player activated, called "that
/// ability" where the trigger says what it targets and "it" where it doesn't, or "it" for an act
/// with no object.
pub(super) fn act_object(acts: Acts, subject: Subject) -> &'static str {
    let aimed = matches!(subject, Subject::A(Filter::Targets { .. }));
    match (acts.has(Act::Crews), acts.has(Act::Saddles)) {
        (true, false) => "that Vehicle",
        (false, true) => "that Mount",
        (true, true) => "that permanent",
        (false, false) if aimed && acts.has(Act::ActivatesAbility) => "that ability",
        // "Copy that ability", of an ability of the creature this is attached to.
        (false, false)
            if matches!(subject, Subject::AttachedTo) && acts.has(Act::ActivatesAbility) =>
        {
            "that ability"
        }
        (false, false) if acts.has(Act::ActivatesBySacrifice) => "that ability",
        (false, false) if acts.has(Act::Milled) => "that card",
        (false, false) if acts.has(Act::Enlists) || acts.has(Act::Connives) => "that creature",
        (false, false) => "it",
    }
}

/// Whose the object an act trigger records is: "that Vehicle's", "that Mount's", or "its";
/// `None` when `trigger` is no act trigger.
pub(super) fn act_possessive(trigger: Option<&Trigger>) -> Option<String> {
    let trigger = trigger?;
    let TriggerEvent::Acts(acts) = trigger.event else {
        return None;
    };
    Some(match act_object(acts, trigger.subject) {
        "it" => "its".to_owned(),
        object => format!("{object}'s"),
    })
}

/// "Whenever a spell or ability causes its controller to shuffle their library", or of some
/// players only "causes you to shuffle your library".
fn own_shuffle_trigger_text(trigger: &Trigger, who: &str, third: bool) -> String {
    if trigger.whose == Players::EachPlayer {
        return "whenever a spell or ability causes its controller to shuffle their library"
            .to_owned();
    }
    let control = if third { "controls" } else { "control" };
    let whose = if third { "their" } else { "your" };
    format!("whenever a spell or ability {who} {control} causes {who} to shuffle {whose} library")
}

/// "scry", "surveils", "scries or surveils", "search their library": the verbs of a player's
/// acts, in the third person when `third`.
fn player_acts(acts: Acts, third: bool) -> String {
    let mut verbs: Vec<&str> = Vec::new();
    if acts.has(Act::Scry) {
        verbs.push(if third { "scries" } else { "scry" });
    }
    if acts.has(Act::ScryBottom) {
        verbs.push(if third {
            "chooses to put one or more cards on the bottom of their library while scrying"
        } else {
            "choose to put one or more cards on the bottom of your library while scrying"
        });
    }
    if acts.has(Act::Surveil) {
        verbs.push(if third { "surveils" } else { "surveil" });
    }
    if acts.has(Act::SearchOwnLibrary) {
        verbs.push(if third {
            "searches their library"
        } else {
            "search your library"
        });
    }
    if acts.has(Act::ShuffleLibrary) {
        verbs.push(if third {
            "shuffles their library"
        } else {
            "shuffle your library"
        });
    }
    activation_verbs(acts, third, &mut verbs);
    for (act, you, they) in [
        (Act::GivesGift, "give a gift", "gives a gift"),
        (Act::Forages, "forage", "forages"),
        (
            Act::CollectsEvidence,
            "collect evidence",
            "collects evidence",
        ),
        (Act::ManifestsDread, "manifest dread", "manifests dread"),
        (Act::SolvesCase, "solve a Case", "solves a Case"),
        (Act::Discovers, "discover", "discovers"),
        (Act::Proliferates, "proliferate", "proliferates"),
        (Act::PaysLife, "pay life", "pays life"),
        (Act::Foretells, "foretell a card", "foretells a card"),
        (Act::Investigate, "investigate", "investigates"),
        (Act::Exerts, "exert a creature", "exerts a creature"),
        (Act::Clashes, "clash", "clashes"),
        (Act::WinsClash, "clash and win", "clashes and wins"),
        (Act::FacesDilemma, "face a dilemma", "faces a dilemma"),
        (
            Act::Randomizes,
            "discard one or more cards at random, select one or more targets at random, choose one \
             or more modes at random, flip one or more coins, or roll one or more dice",
            "discards one or more cards at random, selects one or more targets at random, chooses \
             one or more modes at random, flips one or more coins, or rolls one or more dice",
        ),
        (
            Act::CompletesDungeon,
            "complete a dungeon",
            "completes a dungeon",
        ),
        // In the order Avatar Aang names them.
        (Act::Waterbends, "waterbend", "waterbends"),
        (Act::Earthbends, "earthbend", "earthbends"),
        (Act::Firebends, "firebend", "firebends"),
        (Act::Airbends, "airbend", "airbends"),
    ] {
        if acts.has(act) {
            verbs.push(if third { they } else { you });
        }
    }
    let verbs: Vec<String> = verbs.into_iter().map(str::to_owned).collect();
    list(&verbs, "or")
}

/// Adds to `verbs` those of activating an ability: of an exhaust, ninjutsu, boast, power-up,
/// outlast, eternalize, embalm or loyalty ability, or of any.
fn activation_verbs(acts: Acts, third: bool, verbs: &mut Vec<&str>) {
    if acts.has(Act::ActivatesExhaustMana) {
        verbs.push(if third {
            "activates an exhaust ability"
        } else {
            "activate an exhaust ability"
        });
    } else if acts.has(Act::ActivatesExhaust) {
        verbs.push(if third {
            "activates an exhaust ability that isn't a mana ability"
        } else {
            "activate an exhaust ability that isn't a mana ability"
        });
    }
    if acts.has(Act::ActivatesNinjutsu) {
        verbs.push(if third {
            "activates a ninjutsu ability"
        } else {
            "activate a ninjutsu ability"
        });
    }
    if acts.has(Act::ActivatesBoast) {
        verbs.push(if third {
            "activates a boast ability"
        } else {
            "activate a boast ability"
        });
    }
    if acts.has(Act::ActivatesPowerUp) {
        verbs.push(if third {
            "activates a power-up ability"
        } else {
            "activate a power-up ability"
        });
    }
    if acts.has(Act::ActivatesOutlast) {
        verbs.push(if third {
            "activates an outlast ability"
        } else {
            "activate an outlast ability"
        });
    }
    let graveyard_copy = match (
        acts.has(Act::ActivatesEternalize),
        acts.has(Act::ActivatesEmbalm),
        third,
    ) {
        (false, false, _) => None,
        (true, true, false) => Some("activate an eternalize or embalm ability"),
        (true, true, true) => Some("activates an eternalize or embalm ability"),
        (true, false, false) => Some("activate an eternalize ability"),
        (true, false, true) => Some("activates an eternalize ability"),
        (false, true, false) => Some("activate an embalm ability"),
        (false, true, true) => Some("activates an embalm ability"),
    };
    verbs.extend(graveyard_copy);
    if acts.has(Act::ActivatesLoyalty) {
        verbs.push(if third {
            "activates a loyalty ability"
        } else {
            "activate a loyalty ability"
        });
    }
    if acts.has(Act::ActivatesAbility) || acts.has(Act::ActivatesBySacrifice) {
        verbs.push(if third {
            "activates an ability"
        } else {
            "activate an ability"
        });
    }
}
