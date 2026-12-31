//! The objects an instruction moves, named with where they are: "all graveyards", "target creature
//! card from a graveyard".

use super::super::named::unmarked;
use super::super::zone_moves::put_there;
use crate::effect::{Objects, Players};
use crate::render::Ctx;
use crate::target::TargetKind;

impl Ctx {
    /// Objects an instruction moves: a whole zone is "all cards from target player's
    /// library".
    #[allow(clippy::too_many_lines)] // Exhaustive match over Objects variants.
    pub(in crate::render) fn moved(&mut self, objects: Objects) -> String {
        // "Destroy each creature with mana value 3 or less".
        if let Some((other, filter)) = capped(objects) {
            self.this_named.set(false);
            let each = self.every_object(crate::Zone::Battlefield, filter, false);
            let other = if other { "other " } else { "" };
            return format!("each {other}{each}");
        }
        match objects {
            // "Destroy all other creatures": an instruction on every other one says "all".
            Objects::Other(&Objects::All {
                zone: crate::Zone::Battlefield,
                filter,
            }) if !super::super::references::mentions_owner(filter) => {
                self.this_named.set(false);
                let zone = crate::Zone::Battlefield;
                format!("all other {}", self.every_object(zone, filter, true))
            }
            // "Return target nonland permanent and all other permanents with the same name".
            Objects::And(one, &other @ Objects::Other(&Objects::All { .. })) => {
                format!("{} and {}", self.objects(*one), self.moved(other))
            }
            // "Tap all creatures target player controls".
            Objects::InZoneOf {
                zone: crate::Zone::Battlefield,
                ..
            } => {
                let said = self.taken_from(objects);
                if said.starts_with("all ") || said.starts_with("each ") {
                    said
                } else {
                    format!("all {said}")
                }
            }
            // "Return that card": what died is a card where it went (CR 700.4).
            Objects::TriggeredOn if self.moves_what_died() => {
                let said = self.taken_from(objects);
                if said == "that creature" {
                    "that card".to_owned()
                } else {
                    said
                }
            }
            // "Exile target player's graveyard": a graveyard is named whole.
            Objects::InZoneOf {
                zone: crate::Zone::Graveyard,
                players,
                filter: crate::Filter::Any,
            } => {
                let several = matches!(*players, Players::Target(n) if self.target_is_plural(n));
                let graveyard = if several { "graveyards" } else { "graveyard" };
                format!("{} {graveyard}", self.possessive(*players))
            }
            // Rest in Peace's and Farewell's "exile all graveyards".
            Objects::All {
                zone: crate::Zone::Graveyard,
                filter: crate::Filter::Any,
            } => "all graveyards".to_owned(),
            Objects::InZoneOf {
                zone,
                players,
                filter: crate::Filter::Any,
            } => format!(
                "all cards from {} {}",
                self.possessive(*players),
                crate::render::filters::zone_name(zone)
            ),
            other @ (Objects::This
            | Objects::Target(_)
            | Objects::AttachedTo
            | Objects::Those
            | Objects::Each
            | Objects::VoteLeaders
            | Objects::LastOfThose
            | Objects::GotCounters
            | Objects::LookedAt
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::MovedForPlayer(_)
            | Objects::ExiledThisWay
            | Objects::ExiledForThisCost
            | Objects::CreatedThisWay
            | Objects::PutIntoGraveyardThisWay
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::TriggeredDealer
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::Creator
            | Objects::AttachedToOf(_)
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::And(..)
            | Objects::LibraryTop { .. }
            | Objects::LibraryBottom { .. }
            | Objects::AllButLibraryBottom { .. }
            | Objects::TopOfYourGraveyard(_)
            | Objects::GraveyardTop { .. }
            | Objects::GraveyardBottom(_)
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::BandedWith(_)
            | Objects::BlockedEarlierBy(_)
            | Objects::BlockedThisTurnBy(_)
            | Objects::BlockedOrWasBlockedByThisTurn(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::AssimilatedWithThis
            | Objects::DiedThisTurnDamagedByThis
            | Objects::NotedByThisStill(_)
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::WasAttachedToTarget(..)
            | Objects::HostOfTarget(_)
            | Objects::OtherExiledWithThis
            | Objects::RevealedBy(_)
            | Objects::RevealedAsNamed
            | Objects::DrawnThisTurn(_)
            | Objects::Carried
            | Objects::CarriedPart(_)
            | Objects::CarriedYouControl
            | Objects::All { .. }
            | Objects::InZoneOf { .. }
            | Objects::CardsIn { .. }
            | Objects::Everywhere(_)
            | Objects::Paid(_)
            | Objects::Other(_)) => self.taken_from(other),
        }
    }

    /// Whether the trigger is the death of something other than this object, so that an
    /// instruction that moves it moves a card.
    pub(in crate::render) fn moves_what_died(&self) -> bool {
        self.trigger.is_some_and(|trigger| {
            trigger.event == crate::TriggerEvent::Dies
                && !matches!(trigger.subject, crate::Subject::This)
        })
    }

    /// Objects an instruction takes from where they are, as in "exile target creature card
    /// from a graveyard" or "you may cast target sorcery card from your graveyard".
    pub(in crate::render) fn taken_from(&mut self, objects: Objects) -> String {
        let own = self.own_graveyard_target(objects);
        let first_graveyard_target = matches!(objects, Objects::Target(spec) if
            self.mentioned.get(spec.index()) == Some(&false)
                && self.targets.get(spec.index()).is_some_and(|t| t.kind == TargetKind::GraveyardCard));
        let mut said = self.objects(objects);
        // "Target creature card from defending player's graveyard", whose filter names the
        // graveyard's owner.
        if first_graveyard_target
            && let Objects::Target(spec) = objects
            && (self.targets.get(spec.index())).is_some_and(|t| t.filter.reads_defending_player())
        {
            said = said.replacen(" they own", "", 1);
            if !said.contains("defending player's graveyard") {
                said.push_str(" from defending player's graveyard");
            }
        }
        if own {
            return from_your_graveyard(&said);
        }
        // "Exile target card from an opponent's graveyard", "return all land cards from all
        // graveyards".
        for owner in [
            "an opponent's graveyard",
            "defending player's graveyard",
            "all graveyards",
        ] {
            said = said.replacen(&format!(" in {owner}"), &format!(" from {owner}"), 1);
        }
        // "Target creature card from an opponent's graveyard that was put there from the
        // battlefield this turn" already names its graveyard, and when the card was put there.
        let put_there = match objects {
            Objects::Target(spec) => (self.targets.get(spec.index()))
                .and_then(|target| put_there(target.filter, target.several())),
            _ => None,
        };
        let plain = unmarked(&said);
        let named = plain.ends_with(" graveyard")
            || put_there
                .as_ref()
                .is_some_and(|words| plain.ends_with(words));
        if first_graveyard_target && !named {
            // "Exile up to X target cards from graveyards": X targets may come from several.
            let several = matches!(objects, Objects::Target(spec)
                if self.targets.get(spec.index())
                    .is_some_and(|t| t.count > 1 || t.up_to_x || t.exactly_x || t.up_to_carried || t.up_to_amount.is_some()));
            said.push_str(if several {
                " from graveyards"
            } else {
                " from a graveyard"
            });
            // "... from a graveyard that was put there from anywhere this turn" (Reenact the Crime).
            if let Some(put_there) = put_there {
                said.push(' ');
                said.push_str(&put_there);
            }
        }
        said
    }
}

/// The words of cards all in your graveyard, taken from it. Cards named one after another say
/// the graveyard once, after the last: "up to one target instant card and up to one target
/// sorcery card from your graveyard".
fn from_your_graveyard(said: &str) -> String {
    const IN: &str = " in your graveyard";
    let Some((before, after)) = said.rsplit_once(IN) else {
        return said.to_owned();
    };
    format!("{} from your graveyard{after}", before.replace(IN, ""))
}

/// The battlefield objects whose mana value an effect caps or picks by a chosen quality, and
/// whether this object is left out of them.
fn capped(objects: Objects) -> Option<(bool, crate::Filter)> {
    let (other, inner) = match objects {
        Objects::Other(&inner) => (true, inner),
        inner => (false, inner),
    };
    let Objects::All {
        zone: crate::Zone::Battlefield,
        filter: filter @ crate::Filter::All(parts),
    } = inner
    else {
        return None;
    };
    let caps = |part: &crate::Filter| {
        matches!(
            part,
            crate::Filter::Stat {
                stat: crate::Stat::ManaValue,
                cmp: crate::effect::Comparison::AtMost,
                ..
            } | crate::Filter::Chosen(crate::ChosenKind::Parity)
        )
    };
    parts.iter().any(caps).then_some((other, filter))
}
