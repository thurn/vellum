//! What "not [filter]" says: "nonland", "untapped", "you don't control".

use super::colored::MOST_COMMON_COLOR;
use super::{Ctx, Kind, Noun, alternatives, cast_from_place, combat};
use crate::effect::{Comparison, Objects, Players};
use crate::filter::{Filter, Stat, StatValue};
use crate::ids::Zone;
use crate::render::words::{colors, keywords, list, number, supertypes, types, with_article};
use crate::{Supertypes, Types};

impl Ctx {
    /// Adds what `filters` say together where Oracle text words them as one phrase, returning
    /// whether it did.
    pub(super) fn said_as_one(&mut self, noun: &mut Noun, filters: &[Filter], kind: Kind) -> bool {
        match filters {
            // "Permanent you own but don't control": yours, and an opponent's to control.
            [
                Filter::Owned(Players::You),
                Filter::Not(Filter::Whose(Players::You)),
            ] => noun.suffix("you own but don't control".to_owned()),
            // "Monocolored": one or more colors, and not two or more.
            [Filter::Colored, Filter::Not(Filter::Multicolored)] => {
                noun.adjectives.push("monocolored".to_owned());
            }
            // "Nonland permanents that aren't legendary", written in that order.
            [
                Filter::Not(land @ Filter::Types(Types::LAND)),
                Filter::Not(Filter::Supertypes(Supertypes::LEGENDARY)),
            ] if kind == Kind::Permanent => {
                self.add_not(noun, **land, kind);
                noun.numbered_suffix(
                    "that isn't legendary".to_owned(),
                    "that aren't legendary".to_owned(),
                );
            }
            // "1/1 creature".
            [
                each,
                Filter::Stat {
                    stat: Stat::Power,
                    cmp: Comparison::Equal,
                    value: StatValue::Number(power),
                },
                Filter::Stat {
                    stat: Stat::Toughness,
                    cmp: Comparison::Equal,
                    value: StatValue::Number(toughness),
                },
            ] => {
                self.add(noun, *each, kind);
                noun.first_adjective(&format!("{power}/{toughness}"));
            }
            _ => return false,
        }
        true
    }

    /// "Return all creatures to their owners' hands except for Merfolk, Krakens, Leviathans,
    /// Octopuses, and Serpents": every creature but those of three or more subtypes.
    pub(in crate::render) fn all_creatures_except(&mut self, objects: Objects) -> Option<String> {
        let Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All([Filter::Types(Types::CREATURE), excluded @ ..]),
        } = objects
        else {
            return None;
        };
        if excluded.len() < 3 {
            return None;
        }
        let mut names = Vec::new();
        for &filter in excluded {
            let Filter::Not(&subtype @ Filter::SubtypeWord(_)) = filter else {
                return None;
            };
            names.push(self.noun(subtype, Kind::Permanent).plural(Kind::Permanent));
        }
        Some(format!(
            "return all creatures to their owners' hands except for {}",
            list(&names, "and")
        ))
    }

    /// Adds what "not [filter]" says: "nonland", "untapped", "you don't control".
    #[allow(clippy::too_many_lines)] // One exhaustive match, an arm per filter.
    pub(super) fn add_not(&mut self, noun: &mut Noun, filter: Filter, kind: Kind) {
        match filter {
            Filter::Types(set) => noun
                .adjectives
                .extend(types(set).into_iter().map(|t| format!("non{t}"))),
            Filter::Supertypes(set) => noun
                .adjectives
                .extend(supertypes(set).into_iter().map(|t| format!("non{t}"))),
            Filter::SubtypeWord(word) => noun
                .adjectives
                .push(format!("non-{}", word.read(&self.words).name())),
            Filter::ColorWords(set) => noun.adjectives.extend(
                colors(set.read(&self.words))
                    .into_iter()
                    .map(|c| format!("non{c}")),
            ),
            Filter::Colorless => noun.adjectives.push("colored".to_owned()),
            Filter::Colored => noun.adjectives.push("colorless".to_owned()),
            Filter::NameNotedInDraft(card) => {
                let name = self.noted_name(card);
                noun.suffix(format!("without {name}"));
            }
            Filter::CreatureTypeNotedInDraft(card) => {
                let noted = Self::noted_type(card);
                noun.suffix(format!("that aren't of {noted}"));
            }
            Filter::CreatureTypeCountAtLeast(n) => {
                let count = crate::render::words::number(n);
                noun.suffix(format!("with fewer than {count} creature types"));
            }
            Filter::ColorNotedInDraft(card) => {
                let chosen = Self::noted_colors(card);
                noun.suffix(format!("that's none of {chosen}"));
            }
            Filter::Tapped => noun.adjectives.push("untapped".to_owned()),
            Filter::Attacking => noun.adjectives.push("nonattacking".to_owned()),
            Filter::AttackingAlone => noun.suffix("that isn't attacking alone".to_owned()),
            Filter::AttackingAnotherPlayerThan(objects) => {
                let other = self.objects(*objects);
                noun.suffix(format!(
                    "that isn't attacking a different player than {other}"
                ));
            }
            Filter::AttackingYouOrYourPlaneswalkers => {
                noun.suffix("not attacking you or a planeswalker you control".to_owned());
            }
            Filter::AttackingPlayer(players) => {
                noun.suffix(format!(
                    "that isn't attacking {}",
                    combat::attacked(*players)
                ));
            }
            Filter::AttackingPlayerOrPlaneswalkers(players) => {
                noun.suffix(format!(
                    "not {}",
                    combat::attacked_or_planeswalkers(*players)
                ));
            }
            Filter::DealtDamageThisTurn => {
                noun.suffix("that wasn't dealt damage this turn".to_owned());
            }
            Filter::DealtNoncombatDamageThisTurn => {
                noun.suffix("that wasn't dealt noncombat damage this turn".to_owned());
            }
            Filter::WasCast => noun.suffix("that wasn't cast".to_owned()),
            Filter::CastThisTurnByYou => noun.suffix("you didn't cast this turn".to_owned()),
            Filter::RepresentedByCard => noun.suffix("that isn't a card".to_owned()),
            Filter::SpellCastOrdinalThisTurn(number) => {
                let nth = super::names::nth_spell(number);
                noun.suffix(format!("that isn't {nth}"));
            }
            Filter::PaidWithManaFrom(from) => {
                let mana = super::names::mana_from(from);
                noun.suffix(format!("that no {mana} was spent to cast"));
            }
            Filter::HasDealtDamage => noun.suffix("that hasn't dealt damage yet".to_owned()),
            Filter::HasDealtCombatDamage => {
                noun.suffix("that hasn't dealt combat damage yet".to_owned());
            }
            Filter::DealtDamageAsSourceThisTurn => {
                noun.suffix("that didn't deal damage this turn".to_owned());
            }
            Filter::DealtCombatDamageToYouThisTurn => {
                noun.suffix("that didn't deal combat damage to you this turn".to_owned());
            }
            Filter::AttackedYouThisTurn => {
                noun.suffix("that didn't attack you this turn".to_owned());
            }
            Filter::DealtDamageToYouThisTurn => {
                noun.suffix("that didn't deal damage to you this turn".to_owned());
            }
            Filter::DealtDamageByMatchingThisTurn(by) => {
                noun.suffix(format!("not dealt damage {}", self.damaged_by(*by)));
            }
            Filter::ControlledByDealtCombatDamageBy { sources, at_least } => {
                let who = self.damaged_controller(*sources, at_least);
                noun.suffix(format!("not {who}"));
            }
            Filter::BlockedOrBlockedByMatchingThisTurn(by) => {
                let by = self.met_earlier(*by);
                noun.suffix(format!(
                    "that neither blocked nor was blocked by {by} this turn"
                ));
            }
            Filter::AttackedThisTurn => noun.suffix("that didn't attack this turn".to_owned()),
            Filter::AttackedOrBlockedSinceYourLastUpkeep => {
                noun.suffix("that didn't attack or block since your last upkeep".to_owned());
            }
            Filter::BlockedThisTurn => noun.suffix("that didn't block this turn".to_owned()),
            Filter::CouldHaveAttackedThisTurn => {
                noun.suffix("that couldn't attack this turn".to_owned());
            }
            Filter::AttackedThisCombat => {
                noun.suffix("that didn't attack this combat".to_owned());
            }
            Filter::EnlistedThisCombat => {
                noun.suffix("that didn't enlist a creature this combat".to_owned());
            }
            Filter::Past(fact) => noun.suffix(
                match fact {
                    crate::PastFact::DealtDamageByThis => "it hasn't dealt damage to this game",
                    crate::PastFact::DealtDamageToThisThisTurn => {
                        "that didn't deal damage to it this turn"
                    }
                    crate::PastFact::WasBlockedThisTurn => "that wasn't blocked this turn",
                    crate::PastFact::AttackedDuringYourLastTurn => {
                        "that didn't attack during your last turn"
                    }
                    crate::PastFact::AttackedDuringControllersLastTurn => {
                        "that didn't attack during its controller's last turn"
                    }
                    crate::PastFact::TappedToPayForThis => {
                        "not tapped this turn to pay for its abilities"
                    }
                    crate::PastFact::BlockedOrBecameBlockedSinceYourLastUpkeep => {
                        "that hasn't blocked or been blocked since your last upkeep"
                    }
                    crate::PastFact::PhasedOutWithThis => "that hasn't been phased out with ~",
                }
                .replace('~', &self.this),
            ),
            Filter::TurnedUpThisTurn => {
                noun.suffix("that wasn't turned face up this turn".to_owned());
            }
            Filter::EnteredUnderYouThisTurn => {
                noun.suffix("that didn't enter under your control this turn".to_owned());
            }
            Filter::PutCounterOnThisTurn => {
                noun.suffix("that you haven't put a counter on this turn".to_owned());
            }
            Filter::PutPlusOneCounterOnThisTurn => {
                noun.suffix("that you haven't put a +1/+1 counter on this turn".to_owned());
            }
            Filter::EnteredSinceYourLastTurnEnded => {
                noun.suffix("that didn't enter since your last turn ended".to_owned());
            }
            Filter::EnteredThisTurn => noun.suffix("that didn't enter this turn".to_owned()),
            Filter::CameUnderControlThisTurn => noun.suffix(
                "that its controller has controlled continuously since the turn began".to_owned(),
            ),
            // "That wasn't put there this combat" is said after the graveyard
            // ([`super::super::zone_moves::put_there`]).
            // So is "from anywhere other than the battlefield", of a card put there this turn.
            Filter::PutIntoGraveyardThisCombat
            | Filter::PutIntoGraveyardThisTurn {
                from: Some(Zone::Battlefield),
            } if kind == Kind::Card(Some(Zone::Graveyard)) => {}
            Filter::PutIntoGraveyardThisCombat => {
                noun.suffix("that wasn't put into a graveyard this combat".to_owned());
            }
            Filter::PutIntoGraveyardThisTurn { .. } => {
                noun.suffix("that wasn't put into a graveyard this turn".to_owned());
            }
            Filter::ExiledWithCardsNamed(name) => {
                noun.suffix(format!("you didn't exile with cards named {name}"));
            }
            Filter::DiscardedByYouThisTurn => {
                noun.suffix("that you didn't discard this turn".to_owned());
            }
            Filter::GraveArrival(vellum_card::GraveArrival::Surveilled) => {
                noun.suffix("that you didn't surveil this turn".to_owned());
            }
            Filter::GraveArrival(vellum_card::GraveArrival::Milled) => {
                noun.suffix("that wasn't milled this turn".to_owned());
            }
            Filter::GraveArrival(vellum_card::GraveArrival::DiscardedOrFromLibrary) => {
                noun.suffix(
                    "that wasn't discarded or put into a graveyard from a library this turn"
                        .to_owned(),
                );
            }
            Filter::WithCounter(Some(counter)) => {
                let name = counter.name();
                noun.numbered_suffix(
                    format!("with no {name} counters on it"),
                    format!("with no {name} counters on them"),
                );
            }
            Filter::WithCounter(None) => noun.numbered_suffix(
                "with no counters on it".to_owned(),
                "with no counters on them".to_owned(),
            ),
            Filter::CountersAtLeast(kind, n) => {
                let counters = format!("with fewer than {} {} counters on", number(n), kind.name());
                noun.numbered_suffix(format!("{counters} it"), format!("{counters} them"));
            }
            Filter::Token => noun.adjectives.push("nontoken".to_owned()),
            Filter::FaceDown => noun.adjectives.push("face-up".to_owned()),
            Filter::DoubleFaced => noun.adjectives.push("single-faced".to_owned()),
            Filter::ActivatedThisTurn => {
                noun.suffix("that wasn't activated this turn".to_owned());
            }
            Filter::Nameless => noun.suffix("with a name".to_owned()),
            Filter::Commander => noun.adjectives.push("noncommander".to_owned()),
            Filter::Whose(players) => noun.suffix(self.controls(*players, false)),
            Filter::Owned(players) => {
                let owner = self.zone_owner(*players);
                // "Each permanent you control but don't own".
                let verb = if owner == "your" && noun.has_suffix("you control") {
                    "but don't own"
                } else if owner == "your" {
                    "you don't own"
                } else {
                    "they don't own"
                };
                noun.suffix(verb.to_owned());
            }
            Filter::OwnedByController => noun.suffix("they don't own".to_owned()),
            Filter::Historic => noun.numbered_suffix(
                "that's not historic".to_owned(),
                "that aren't historic".to_owned(),
            ),
            Filter::HasAdventure => noun.numbered_suffix(
                "that doesn't have an Adventure".to_owned(),
                "that don't have an Adventure".to_owned(),
            ),
            Filter::HasCumulativeUpkeep => noun.numbered_suffix(
                "that doesn't have cumulative upkeep".to_owned(),
                "that don't have cumulative upkeep".to_owned(),
            ),
            Filter::EnchantsCreature => noun.suffix("without enchant creature".to_owned()),
            Filter::HasForetell => noun.suffix("without foretell".to_owned()),
            Filter::Chosen(crate::ChosenKind::Parity) => {
                noun.suffix("without mana value of the chosen quality".to_owned());
            }
            // "Creatures that aren't of the chosen type".
            Filter::Chosen(crate::ChosenKind::CreatureType) => noun.numbered_suffix(
                "that isn't of the chosen type".to_owned(),
                "that aren't of the chosen type".to_owned(),
            ),
            Filter::Named(name) => noun.suffix(format!("not named {name}")),
            Filter::NameFirstPrintedIn(set) => noun.suffix(format!(
                "with a name not originally printed in the {} expansion",
                set.name
            )),
            Filter::LastCardDrawnThisTurn => {
                noun.suffix("you didn't draw last this turn".to_owned());
            }
            Filter::TargetedByAbilityOf(source) => {
                let from = self.ability_source(*source);
                noun.numbered_suffix(
                    format!("that isn't the target of an ability from {from}"),
                    format!("that aren't the targets of abilities from {from}"),
                );
            }
            // "Target attacking creature without flying": a creature lacking one keyword. A
            // set of several keywords means having all of them, which "without a and b"
            // would misstate, so it keeps the general "that isn't ..." form.
            Filter::Keywords(set) if keywords(set).len() == 1 => {
                noun.before_opponents(format!("without {}", keywords(set)[0]));
            }
            Filter::SharesCreatureTypeWith(_)
            | Filter::SharesColorWith(_)
            | Filter::SharesLandTypeWith(_) => {
                self.shares_with(noun, filter, ("doesn't share", "don't share"));
            }
            Filter::SharesColorWithLibraryTop => noun.numbered_suffix(
                "that doesn't share a color with that card".to_owned(),
                "that don't share a color with that card".to_owned(),
            ),
            Filter::SharesMostCommonColor => noun.numbered_suffix(
                format!("that doesn't share a color with {MOST_COMMON_COLOR}"),
                format!("that don't share a color with {MOST_COMMON_COLOR}"),
            ),
            Filter::CastFrom(zone) if zone != Zone::Hand => {
                noun.suffix(format!("that wasn't cast from {}", cast_from_place(zone)));
            }
            Filter::CastFrom(_) => noun.numbered_suffix(
                "that wasn't cast from its owner's hand".to_owned(),
                "that weren't cast from their owners' hands".to_owned(),
            ),
            Filter::SharesNameWithAnother(other) => noun.suffix(format!(
                "that doesn't have the same name as {}",
                self.another_named(*other)
            )),
            // "A Room card that doesn't have the same name as a Room you control".
            Filter::SameNameAs(objects @ Objects::All { .. }) => {
                let one = with_article(&self.one_of_counted(*objects));
                noun.suffix(format!("that doesn't have the same name as {one}"));
            }
            Filter::OneOf(Objects::Paid(vellum_card::CostAction::Tap)) => {
                noun.suffix("other than the creature tapped this way".to_owned());
            }
            // "A permanent other than that creature or this Equipment".
            Filter::OneOf(objects) => {
                let was = std::mem::replace(&mut self.excluding, true);
                let excluded = self.objects(*objects);
                self.excluding = was;
                noun.suffix(format!("other than {excluded}"));
            }
            // "That doesn't share a creature type with a creature you control or a creature card in
            // your graveyard."
            Filter::AnyOf(
                [
                    Filter::SharesCreatureTypeWith(permanent),
                    Filter::SharesCreatureTypeWithObjects(cards @ Objects::InZoneOf { .. }),
                ],
            ) => {
                let permanent = self.noun(**permanent, Kind::Permanent);
                let one = permanent.indefinite(Kind::Permanent);
                let card = with_article(&self.one_of_counted(**cards));
                noun.numbered_suffix(
                    format!("that doesn't share a creature type with {one} or {card}"),
                    format!("that don't share a creature type with {one} or {card}"),
                );
            }
            Filter::AnyOf(parts)
                if alternatives::is_outlaw(parts) && !self.words.changes_subtypes() =>
            {
                noun.adjectives.push("non-outlaw".to_owned());
            }
            Filter::AnyOf(parts)
                if !parts.is_empty()
                    && parts.iter().all(
                        |p| matches!(p, Filter::Keywords(set) if keywords(*set).len() == 1),
                    ) =>
            {
                let names: Vec<String> = parts
                    .iter()
                    .filter_map(|p| {
                        if let Filter::Keywords(set) = p {
                            keywords(*set).into_iter().next()
                        } else {
                            None
                        }
                    })
                    .collect();
                noun.suffix(format!("without {}", list(&names, "or")));
            }
            Filter::AnyOf(parts)
                if !parts.is_empty() && parts.iter().all(|p| matches!(p, Filter::OneOf(_))) =>
            {
                let was = std::mem::replace(&mut self.excluding, true);
                let excluded: Vec<String> = parts
                    .iter()
                    .filter_map(|part| {
                        if let Filter::OneOf(objects) = part {
                            Some(self.objects(**objects))
                        } else {
                            None
                        }
                    })
                    .collect();
                self.excluding = was;
                noun.suffix(format!("other than {}", list(&excluded, "or")));
            }
            Filter::Any
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::ManaCostHasColor(_)
            | Filter::HasPhyrexianMana
            | Filter::Keywords(_)
            | Filter::HasWarp
            | Filter::WasKicked
            | Filter::Warped
            | Filter::Foretold
            | Filter::Suspended
            | Filter::Goaded
            | Filter::Renowned
            | Filter::Stickered(_)
            | Filter::Suspected
            | Filter::Prepared
            | Filter::Greatest(..)
            | Filter::SameNameAsSpellCastThisTurn
            | Filter::GreatestOfController(..)
            | Filter::GreatestAmong(..)
            | Filter::ControllerControls(_)
            | Filter::ControllerHasAtMost(..)
            | Filter::LeastOfController(..)
            | Filter::Least(..)
            | Filter::AttachedTo(_)
            | Filter::AttachedToPlayer(_)
            | Filter::InCombatWith(..)
            | Filter::AttackingSameAs(_)
            | Filter::ProtectedBy(_)
            | Filter::Transformed
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::HasFreerunning
            | Filter::HasDisguise
            | Filter::HasMadness
            | Filter::HasMorph
            | Filter::HasProtection
            | Filter::HasPartner
            | Filter::HasAwaken
            | Filter::HasMutate
            | Filter::HasCascade
            | Filter::HasDisturb
            | Filter::HasEmbalm
            | Filter::HasEternalize
            | Filter::HasKicker
            | Filter::HasCycling
            | Filter::HasUnearth
            | Filter::HasLevelUp
            | Filter::HasModular
            | Filter::HasFading
            | Filter::HasSuspend
            | Filter::CreatedWithThis
            | Filter::CommanderKeyword(_)
            | Filter::Modal
            | Filter::CrewedByThisThisTurn
            | Filter::BandedWithThis
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::CrewedThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::EquippedWith(_)
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::ColorCount(_)
            | Filter::EnchantedByAnother
            | Filter::SharesCreatureTypeWithThis
            | Filter::HasActivatedAbility
            | Filter::HasNonManaActivatedAbility
            | Filter::HasTapAbility
            | Filter::HasRampage
            | Filter::HasManaAbility
            | Filter::CouldProduceColorless
            | Filter::WithToxic
            | Filter::NoAbilities
            | Filter::SameNameAs(_)
            | Filter::SameNameAsSplicedOnto(_)
            | Filter::SharesCardTypeWith(_)
            | Filter::SharesCreatureTypeWithObjects(_)
            | Filter::SharesColorWithObjects(_)
            | Filter::SharesOneOf(..)
            | Filter::CouldBeTargetedBy(_)
            | Filter::EnchantableByAll(_)
            | Filter::CouldEnchant(_)
            | Filter::Chosen(_)
            | Filter::ChosenNumberIs(_)
            | Filter::Targets { .. }
            | Filter::SharesColorWithThis
            | Filter::SharesColorWithLastSpellCast
            | Filter::SharesColorWithActivationMana
            | Filter::InZone(_)
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::Not(_)
            | Filter::All(_)
            | Filter::AnyOf(_) => {
                let inner = self.noun(filter, kind);
                noun.suffix(format!("that isn't {}", inner.indefinite(kind)));
            }
        }
    }

    /// "That shares a color with a creature you control", or "that doesn't share a land type with a
    /// land you control", with `verb` for one object and for several.
    pub(super) fn shares_with(&mut self, noun: &mut Noun, filter: Filter, verb: (&str, &str)) {
        let (quality, other) = match filter {
            Filter::SharesCreatureTypeWith(other) => ("creature type", other),
            Filter::SharesColorWith(other) => ("color", other),
            Filter::SharesLandTypeWith(other) => ("land type", other),
            _ => unreachable!("only a filter that compares with another permanent shares with it"),
        };
        let other = if matches!(filter, Filter::SharesCreatureTypeWith(_))
            && *other == Filter::YOUR_COMMANDER_CARD
        {
            "your commander".to_owned()
        } else {
            (self.noun(*other, Kind::Permanent)).indefinite(Kind::Permanent)
        };
        noun.numbered_suffix(
            format!("that {} a {quality} with {other}", verb.0),
            format!("that {} a {quality} with {other}", verb.1),
        );
    }
}
