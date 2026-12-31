//! Phrases for whether a turn tally happened or did not happen.

use crate::effect::{Amount, Comparison, Condition, Span, Tally};
use crate::{Filter, Zone};

use super::super::amounts::{has_done, span_words};
use super::super::dice::a_result;
use super::super::words::{mana_color, with_article};
use super::turn_history::cast_zone;

/// "[Who] gained life this turn", "[who] descended this turn", "a creature died this turn":
/// that the tally happened at least once.
#[allow(
    clippy::too_many_lines,
    reason = "one exhaustive match, an arm per tally"
)]
pub(super) fn happened_phrase(who: &str, you: bool, tally: Tally, span: Span) -> String {
    let when = span_words(span);
    match tally {
        // A spell has at least one card type, so one type among them is one spell.
        Tally::SpellsCast | Tally::SpellCardTypes => {
            format!(
                "{who}{} a spell {when}",
                has_done(you, span, "cast", "cast")
            )
        }
        Tally::SpellsCastFromHand => format!(
            "{who}{} a spell from {} hand {when}",
            has_done(you, span, "cast", "cast"),
            whose(who, you)
        ),
        Tally::InstantsAndSorceriesCast => format!(
            "{who}{} an instant or sorcery spell {when}",
            has_done(you, span, "cast", "cast")
        ),
        Tally::SpellsCastMatching(&Filter::CastFrom(zone)) if zone != Zone::Hand => format!(
            "{who}{} a spell from {} {when}",
            has_done(you, span, "cast", "cast"),
            if zone == Zone::Graveyard {
                "a graveyard"
            } else {
                cast_zone(zone)
            }
        ),
        Tally::SpellsCastMatching(_) => format!(
            "{who}{} one of those spells {when}",
            has_done(you, span, "cast", "cast")
        ),
        Tally::CardsDrawn => {
            format!(
                "{who}{} a card {when}",
                has_done(you, span, "drew", "drawn")
            )
        }
        Tally::AttackersDeclared => format!("{who} attacked {when}"),
        Tally::LifeLost => format!("{who} lost life {when}"),
        Tally::LifeGained => format!("{who} gained life {when}"),
        Tally::DamageSources => format!("a source {who} controlled dealt damage {when}"),
        Tally::EnergyPaidOrLost => {
            let paid = has_done(you, span, "paid or lost", "paid or lost");
            format!("{who}{paid} {{E}} {when}")
        }
        Tally::CountersRemoved(kind) => format!(
            "{} was removed from a permanent {who} controlled {when}",
            with_article(&format!("{} counter", kind.name()))
        ),
        Tally::CreaturesAttacked if who == "a player" => format!("a creature attacked {when}"),
        Tally::CreaturesAttacked => format!("a creature {who} controlled attacked {when}"),
        // `Ctx::put_into_exile` words it by its players.
        Tally::CardsPutIntoExile => format!("a card was put into exile {when}"),
        Tally::ZoneMoves(_) => {
            format!("a card was put into {} graveyard {when}", whose(who, you))
        }
        Tally::CreaturesDied if who == "a player" => format!("a creature died {when}"),
        Tally::CreaturesDied => {
            format!("a creature died under {} control {when}", whose(who, you))
        }
        Tally::Descended => format!("{who} descended {when}"),
        Tally::Crimes if you && span == Span::ThisTurn => {
            format!("you've committed a crime {when}")
        }
        Tally::Crimes => format!("{who} committed a crime {when}"),
        Tally::CardsCycled => format!("{who} cycled a card {when}"),
        Tally::DiceRolled => format!(
            "{who}{} a die {when}",
            has_done(you, span, "rolled", "rolled")
        ),
        Tally::AttractionsVisited => format!(
            "{who}{} an Attraction {when}",
            has_done(you, span, "visited", "visited")
        ),
        Tally::RolledValue(n) => format!(
            "{who}{} {} {when}",
            has_done(you, span, "rolled", "rolled"),
            a_result(n)
        ),
        Tally::LandsTappedForMana => format!("{who} tapped a land for mana {when}"),
        Tally::GuessesAndPiles => format!("{who} caused a guess or a pile {when}"),
        Tally::DilemmasFaced => format!("{who} faced a dilemma {when}"),
        Tally::TokensCreated | Tally::CreatedMatching(_) => {
            format!("{who} created a token {when}")
        }
        Tally::PutNontoken => {
            format!("{who} put a nontoken permanent onto the battlefield {when}")
        }
        Tally::SpellsPaidFrom(s) => format!(
            "{who} cast a spell {when} with mana from {}",
            with_article(s.name())
        ),
        Tally::SpellsCastManaValue | Tally::GreatestCastManaValue(_) => format!(
            "{who}{} a spell with mana value 1 or greater {when}",
            has_done(you, span, "cast", "cast")
        ),
        Tally::PermanentsLeft => {
            let whose = whose(who, you);
            format!("a permanent left the battlefield under {whose} control {when}")
        }
        Tally::NonlandsLeft => {
            let whose = whose(who, you);
            format!("a nonland permanent left the battlefield under {whose} control {when}")
        }
        Tally::PowerDied(_) => {
            let whose = whose(who, you);
            format!("creatures with total power 1 or greater died under {whose} control {when}")
        }
        Tally::SpellsWarped => format!("{who} warped a spell {when}"),
        Tally::CardsLeftGraveyard => {
            format!("a card left {} graveyard {when}", whose(who, you))
        }
        Tally::CardsDiscarded => format!("{who} discarded a card {when}"),
        Tally::ExhaustActivations => format!("{who} activated an exhaust ability {when}"),
        Tally::PlaneswalkerLoyaltyActivations => {
            format!("{who} activated a loyalty ability of a planeswalker {when}")
        }
        Tally::GraveyardActivations => format!(
            "{who}{} an ability of a card in a graveyard {when}",
            has_done(you, span, "activated", "activated")
        ),
        Tally::CreaturesExiled => {
            let whose = whose(who, you);
            format!("a creature was exiled under {whose} control {when}")
        }
        Tally::CreaturesLeft => {
            let whose = whose(who, you);
            format!("a creature left the battlefield under {whose} control {when}")
        }
        Tally::LandsEntered | Tally::CreaturesEntered | Tally::ArtifactsEntered => {
            let whose = whose(who, you);
            let what = entered_noun(tally);
            let article = if matches!(tally, Tally::ArtifactsEntered) {
                "an"
            } else {
                "a"
            };
            format!("{article} {what} entered the battlefield under {whose} control {when}")
        }
        Tally::SearchedLibrary => format!("{who} searched {} library {when}", their(you)),
        Tally::NoncreatureDestroyedByOpponent => format!(
            "a noncreature permanent under {} control was destroyed {when} by a spell or ability an opponent controlled",
            whose(who, you)
        ),
        Tally::CreatureSpellCounteredByOpponent => format!(
            "a creature spell {who} cast {when} was countered by a spell or ability an opponent controlled"
        ),
        Tally::OpponentsAttacked => format!("{who} attacked an opponent {when}"),
        Tally::CombatSourcesToPlayers => {
            format!("a creature {who} controlled dealt combat damage to a player {when}")
        }
        Tally::DistinctCreaturesDealtDamageTo => format!(
            "{who}{} dealt damage by a creature {when}",
            has_done(you, span, "was", "been")
        ),
        Tally::EnteredMatching(_) => format!(
            "a permanent entered under {} control {when}",
            whose(who, you)
        ),
        Tally::DealtDamage => format!("{who} was dealt damage {when}"),
        Tally::DamageTaken => format!(
            "{who} {} dealt damage {when}",
            if you { "were" } else { "was" }
        ),
        Tally::PutCounterOnCreature(kind) => {
            let put = has_done(you, span, "put", "put");
            format!(
                "{who}{put} one or more {} counters on a creature {when}",
                kind.name()
            )
        }
        Tally::PlusOnePlacedOnOwnCreatures => {
            let put = has_done(you, span, "put", "put");
            let whose = whose(who, you);
            format!(
                "{who}{put} one or more +1/+1 counters on a creature under {whose} control {when}"
            )
        }
        Tally::CountersPutOnYourPermanents(kind) => {
            let counter = kind.map_or_else(
                || "counter".to_owned(),
                |kind| format!("{} counter", kind.name()),
            );
            format!(
                "{} was put on a permanent under {} control {when}",
                with_article(&counter),
                whose(who, you)
            )
        }
        Tally::CombatDamageTaken if you && span == Span::SinceYourLastTurn => {
            format!("you've been dealt combat damage {when}")
        }
        Tally::CombatDamageTaken => format!(
            "{who} {} dealt combat damage {when}",
            if you { "were" } else { "was" }
        ),
        Tally::NoncombatDamageTaken => format!(
            "{who} {} dealt noncombat damage {when}",
            if you { "were" } else { "was" }
        ),
        Tally::NoncombatDamage(color) => format!(
            "a {} source {who} controlled dealt noncombat damage {when}",
            mana_color(color)
        ),
        Tally::PlayedFromElsewhere => format!(
            "{who} played a land or cast a spell {when} from anywhere other than {} hand",
            if you { "your" } else { "their" }
        ),
        Tally::PlayedFromExile => format!("{who} played a card from exile {when}"),
        Tally::Surveiled if you && span == Span::ThisTurn => {
            format!("you've surveilled {when}")
        }
        Tally::Surveiled => format!("{who} surveilled {when}"),
        Tally::Scried if you && span == Span::ThisTurn => format!("you've scried {when}"),
        Tally::Scried => format!("{who} scried {when}"),
        Tally::ManaSpentOnSpells => format!("{who} spent mana to cast spells {when}"),
        // A permanent has at least one card type, so one type among them is one permanent.
        Tally::PermanentsSacrificed | Tally::SacrificedTypes => {
            format!("{who} sacrificed a permanent {when}")
        }
        Tally::CombatVictimsByName(name) => format!(
            "{who} {} dealt combat damage {when} by a creature named {name}",
            if you { "were" } else { "was" }
        ),
        Tally::SacrificedMatching(_) => format!("{who} sacrificed one of those permanents {when}"),
    }
}

/// The words after "you haven't" for the tallies that Oracle text says so of, as long as `span`
/// goes on; the others say "you didn't" ([`base_verb`]).
pub(super) fn not_done_yet(tally: Tally, span: Span) -> Option<&'static str> {
    if span == Span::SinceYourLastTurn {
        return (tally == Tally::CombatDamageTaken).then_some("been dealt combat damage");
    }
    if span != Span::ThisTurn {
        return None;
    }
    if tally == Tally::ExhaustActivations {
        Some("activated an exhaust ability")
    } else if tally == Tally::SpellsCastFromHand {
        Some("cast a spell from your hand")
    } else {
        None
    }
}

/// The verb after "you didn't": "gain life", "descend", "cast a spell".
pub(super) const fn base_verb(tally: Tally) -> Option<&'static str> {
    Some(match tally {
        Tally::SpellsCast | Tally::SpellCardTypes => "cast a spell",
        Tally::SpellsCastFromHand => "cast a spell from hand",
        Tally::InstantsAndSorceriesCast => "cast an instant or sorcery spell",
        Tally::CardsDrawn => "draw a card",
        Tally::AttackersDeclared => "attack with a creature",
        Tally::OpponentsAttacked => "attack an opponent",
        Tally::LifeLost => "lose life",
        Tally::LifeGained => "gain life",
        Tally::Descended => "descend",
        Tally::Crimes => "commit a crime",
        Tally::DilemmasFaced => "face a dilemma",
        Tally::CardsCycled => "cycle a card",
        Tally::DiceRolled => "roll a die",
        Tally::AttractionsVisited => "visit an Attraction",
        Tally::LandsTappedForMana => "tap a land for mana",
        Tally::GuessesAndPiles => "cause a guess or a pile",
        Tally::TokensCreated => "create a token",
        Tally::PutNontoken => "put a nontoken permanent onto the battlefield",
        Tally::SpellsCastManaValue => "cast a spell with mana value 1 or greater",
        Tally::ManaSpentOnSpells => "spend mana to cast spells",
        Tally::PermanentsSacrificed | Tally::SacrificedTypes => "sacrifice a permanent",
        Tally::PlayedFromElsewhere => "play a land or cast a spell from anywhere other than a hand",
        Tally::PlayedFromExile => "play a card from exile",
        Tally::Surveiled => "surveil",
        Tally::Scried => "scry",
        Tally::CardsDiscarded => "discard a card",
        Tally::ExhaustActivations => "activate an exhaust ability",
        Tally::PlaneswalkerLoyaltyActivations => "activate a loyalty ability of a planeswalker",
        Tally::GraveyardActivations => "activate an ability of a card in a graveyard",
        Tally::SpellsWarped => "warp a spell",
        Tally::EnergyPaidOrLost => "pay or lose {E}",
        Tally::CreaturesDied
        | Tally::CreaturesExiled
        | Tally::CreaturesLeft
        | Tally::CardsPutIntoExile
        | Tally::PermanentsLeft
        | Tally::NonlandsLeft
        | Tally::DealtDamage
        | Tally::CombatDamageTaken
        | Tally::NoncombatDamageTaken
        | Tally::CountersPutOnYourPermanents(_)
        | Tally::DamageTaken
        | Tally::PutCounterOnCreature(_)
        | Tally::PlusOnePlacedOnOwnCreatures
        | Tally::NoncombatDamage(_)
        | Tally::CardsLeftGraveyard
        | Tally::LandsEntered
        | Tally::ArtifactsEntered
        | Tally::CreaturesEntered
        | Tally::EnteredMatching(_)
        | Tally::CreatedMatching(_)
        | Tally::DamageSources
        | Tally::CreaturesAttacked
        | Tally::ZoneMoves(_)
        | Tally::CountersRemoved(_)
        | Tally::RolledValue(_)
        | Tally::SearchedLibrary
        | Tally::NoncreatureDestroyedByOpponent
        | Tally::CreatureSpellCounteredByOpponent
        | Tally::DistinctCreaturesDealtDamageTo
        | Tally::CombatSourcesToPlayers
        | Tally::SacrificedMatching(_)
        | Tally::GreatestCastManaValue(_)
        | Tally::PowerDied(_)
        | Tally::SpellsCastMatching(_)
        | Tally::SpellsPaidFrom(_)
        | Tally::CombatVictimsByName(_) => return None,
    })
}

/// "You've scried or surveilled this turn", "you've cast a spell from a graveyard or activated an
/// ability of a card in a graveyard this turn": two things one player did this turn, whose sentences
/// `each` holds, share their first and last words.
pub(super) fn scried_or_surveilled(conditions: &[Condition], each: &[String]) -> Option<String> {
    let did = |condition: &Condition| {
        matches!(
            condition,
            Condition::Compare(
                Amount::Tally(
                    _,
                    Tally::Scried
                        | Tally::Surveiled
                        | Tally::SpellsCastMatching(Filter::CastFrom(_))
                        | Tally::GraveyardActivations,
                    Span::ThisTurn
                ),
                Comparison::AtLeast,
                Amount::Fixed(1)
            )
        )
    };
    let ([_, _], [first, second]) = (conditions, each) else {
        return None;
    };
    let second = second.strip_prefix("you've ")?;
    (conditions.iter().all(did)).then_some(())?;
    Some(format!("{} or {second}", first.strip_suffix(" this turn")?))
}

/// What a tally of permanents that entered the battlefield counts: "land", "artifact" or
/// "creature".
pub(super) const fn entered_noun(tally: Tally) -> &'static str {
    if matches!(tally, Tally::LandsEntered) {
        "land"
    } else if matches!(tally, Tally::ArtifactsEntered) {
        "artifact"
    } else {
        "creature"
    }
}

/// "Your", or "their" of a player just named: "an opponent searched their library".
pub(super) const fn their(you: bool) -> &'static str {
    if you { "your" } else { "their" }
}

/// "Your", or "[who]'s", before "control".
pub(super) fn whose(who: &str, you: bool) -> String {
    if you {
        "your".to_owned()
    } else {
        format!("{who}'s")
    }
}
