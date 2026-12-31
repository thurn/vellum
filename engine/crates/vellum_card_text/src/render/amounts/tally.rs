//! Turn tallies as amounts ([`Amount::Tally`]): "the amount of life you gained this turn", "the
//! number of spells you cast this turn", "the number of creatures that died this turn".

use crate::effect::{Players, Span, Tally};

use super::super::Ctx;
use super::super::dice::a_result;
use super::super::filters::Kind;
use super::super::words::{mana_color, with_article};

impl Ctx {
    /// "The number of [creatures] that entered the battlefield under [players'] control [when]".
    fn entered_amount(&mut self, what: &str, players: Players, when: &str) -> String {
        let whose = self.possessive(players);
        format!("the number of {what} that entered the battlefield under {whose} control {when}")
    }

    /// "The number of [creatures] that left the battlefield under [players'] control [when]".
    fn left_amount(&mut self, what: &str, players: Players, when: &str) -> String {
        let whose = self.possessive(players);
        format!("the number of {what} that left the battlefield under {whose} control {when}")
    }

    /// "The number of cards put into exile this turn", or of one player's.
    fn exiled_amount(&mut self, players: Players, when: &str) -> String {
        if players == Players::EachPlayer {
            return format!("the number of cards put into exile {when}");
        }
        let whose = self.possessive(players);
        format!("the number of {whose} cards put into exile {when}")
    }

    /// "The number of [tally] [players] [span]", the sum over the players: the life they
    /// gained or lost, the spells they cast, the cards they drew, the creatures that died.
    pub(in crate::render) fn tally_amount(
        &mut self,
        players: Players,
        tally: Tally,
        span: Span,
    ) -> String {
        let when = span_words(span);
        // Before the player is named, which would make a target of theirs "that player".
        if let Tally::ZoneMoves(moves) = tally {
            return self.moves_amount(players, moves, when);
        }
        let every = players == Players::EachPlayer;
        let you = players == Players::You;
        let who = self.player(players);
        match tally {
            // "The number of spells cast this turn": every player's, naming none.
            Tally::SpellsCast if every && span == Span::ThisTurn => {
                format!("the number of spells cast {when}")
            }
            Tally::SpellsCast => {
                let cast = has_done(you, span, "cast", "cast");
                format!("the number of spells {who}{cast} {when}")
            }
            Tally::SpellsCastFromHand => {
                let cast = has_done(you, span, "cast", "cast");
                let whose = self.possessive(players);
                format!("the number of spells {who}{cast} from {whose} hand {when}")
            }
            Tally::InstantsAndSorceriesCast => {
                let cast = has_done(you, span, "cast", "cast");
                format!("the number of instant and sorcery spells {who}{cast} {when}")
            }
            Tally::SpellsCastMatching(filter) => {
                let spells = self.noun(*filter, Kind::Spell).some_of_each(Kind::Spell);
                // The player an ability triggered on has been named: "they've cast".
                let cast = if players == Players::ThatPlayer && span == Span::ThisTurn {
                    "they've cast".to_owned()
                } else {
                    format!("{who}{}", has_done(you, span, "cast", "cast"))
                };
                format!("the number of {spells} {cast} {when}")
            }
            Tally::CardsDrawn => {
                let drew = has_done(you, span, "drew", "drawn");
                format!("the number of cards {who}{drew} {when}")
            }
            Tally::AttackersDeclared => {
                format!("the number of creatures {who} attacked with {when}")
            }
            // The player already named, not each of them again: "each opponent loses life equal
            // to the life that player lost this turn" (Gul Dukat, Colonial Prefect), where "the
            // amount of life each opponent lost" would be their total.
            // Abaddon the Despoiler's "where X is the total amount of life your opponents have
            // lost this turn".
            Tally::LifeLost
                if self.where_x && players == Players::EachOpponent && span == Span::ThisTurn =>
            {
                "the total amount of life your opponents have lost this turn".to_owned()
            }
            Tally::LifeLost if players == Players::ThatPlayer => {
                format!("the life that player lost {when}")
            }
            Tally::LifeLost => format!("the amount of life {who} lost {when}"),
            Tally::LifeGained => format!("the amount of life {who} gained {when}"),
            Tally::CombatDamageTaken => {
                format!("the amount of combat damage {who} was dealt {when}")
            }
            Tally::NoncombatDamageTaken if players == Players::EachOpponent => {
                format!("the total amount of noncombat damage dealt to your opponents {when}")
            }
            Tally::NoncombatDamageTaken => {
                format!("the amount of noncombat damage {who} was dealt {when}")
            }
            Tally::DamageTaken => format!("the amount of damage {who} was dealt {when}"),
            Tally::DamageTakenFrom(sources) => {
                let by = self
                    .noun(*sources, Kind::Permanent)
                    .some_of_each(Kind::Permanent);
                format!("the damage dealt to {who} so far {when} by {by}")
            }
            Tally::PutCounterOnCreature(kind) => format!(
                "the number of {} counters {who} put on creatures {when}",
                kind.name()
            ),
            Tally::PlusOnePlacedOnOwnCreatures => {
                let put = has_done(you, span, "put", "put");
                let whose = self.possessive(players);
                format!(
                    "the number of +1/+1 counters {who}{put} on creatures under {whose} control {when}"
                )
            }
            Tally::CountersPutOnYourPermanents(kind) => format!(
                "the number of {} put on permanents under {} control {when}",
                counters_of(kind),
                self.possessive(players)
            ),
            Tally::NoncombatDamage(color) => format!(
                "the amount of noncombat damage {} sources {who} controlled dealt {when}",
                mana_color(color)
            ),
            Tally::DamageSources | Tally::CreaturesAttacked | Tally::ZoneMoves(_) => {
                remembered_amount(players, tally, &who, when)
            }
            Tally::CreaturesDied if every => format!("the number of creatures that died {when}"),
            Tally::CreaturesDied if players == Players::You => {
                format!("the number of creatures that died under your control {when}")
            }
            Tally::CreaturesDied => {
                format!("the number of creatures {who} controlled that died {when}")
            }
            Tally::Descended => format!("the number of times {who} descended {when}"),
            Tally::Crimes => format!("the number of crimes {who} committed {when}"),
            Tally::SpellsCastManaValue => {
                let cast = has_done(you, span, "cast", "cast");
                format!("the total mana value of spells {who}{cast} {when}")
            }
            Tally::GreatestCastManaValue(filter) => {
                let spells = self.noun(*filter, Kind::Spell);
                let spells = spells.phrase_joined(Kind::Spell, true, "and");
                let cast = has_done(you, span, "cast", "cast");
                format!("the greatest mana value among {spells} {who}{cast} {when}")
            }
            Tally::PowerDied(filter) => {
                let creatures = self.noun(*filter, Kind::Permanent);
                let creatures = creatures.some_of_each(Kind::Permanent);
                let whose = if every {
                    String::new()
                } else {
                    format!(" under {} control", self.possessive(players))
                };
                format!("the total power of {creatures} that died{whose} {when}")
            }
            Tally::SpellCardTypes => {
                let cast = has_done(you, span, "cast", "cast");
                format!("the number of card types among spells {who}{cast} {when}")
            }
            Tally::SacrificedTypes => {
                let sacrificed = has_done(you, span, "sacrificed", "sacrificed");
                format!("the number of card types among permanents {who}{sacrificed} {when}")
            }
            Tally::CombatVictimsByName(name) => {
                format!("the number of {who} dealt combat damage {when} by a creature named {name}")
            }
            Tally::TokensCreated => format!("the number of tokens {who} created {when}"),
            Tally::CreatedMatching(filter) => {
                let kind = self.noun(*filter, Kind::Permanent);
                let kind = kind.singular(Kind::Permanent);
                format!("the number of {kind} tokens {who} created {when}")
            }
            Tally::PutNontoken => {
                format!("the number of nontoken permanents {who} put onto the battlefield {when}")
            }
            Tally::SpellsPaidFrom(subtype) => {
                let cast = has_done(you, span, "cast", "cast");
                format!(
                    "the number of spells {who}{cast} {when} that mana from {} was spent to cast",
                    with_article(subtype.name())
                )
            }
            Tally::LandsTappedForMana => {
                format!("the number of lands {who} tapped for mana {when}")
            }
            Tally::CardsCycled => format!("the number of cards {who} cycled {when}"),
            Tally::DiceRolled => {
                let rolled = has_done(you, span, "rolled", "rolled");
                format!("the number of dice {who}{rolled} {when}")
            }
            Tally::AttractionsVisited => {
                let visited = has_done(you, span, "visited", "visited");
                format!("the number of Attractions {who}{visited} {when}")
            }
            Tally::RolledValue(n) => {
                let rolled = has_done(you, span, "rolled", "rolled");
                format!("the number of times {who}{rolled} {} {when}", a_result(n))
            }
            Tally::GuessesAndPiles => format!(
                "the number of spells and abilities that caused one or more players to guess or \
                 to group cards or permanents into a pile {when}"
            ),
            Tally::DilemmasFaced => {
                let faced = has_done(you, span, "faced", "faced");
                format!("the number of dilemmas {who}{faced} {when}")
            }
            // A flag kind is a number only in a comparison with 0 or 1, which `check` keeps to
            // conditions (`render::conditions::tally`).
            Tally::PermanentsLeft => self.left_amount("permanents", players, when),
            Tally::NonlandsLeft => self.left_amount("nonland permanents", players, when),
            Tally::SpellsWarped => format!("the number of spells {who} warped {when}"),
            Tally::EnergyPaidOrLost => {
                let paid = has_done(you, span, "paid or lost", "paid or lost");
                format!("the amount of {{E}} {who}{paid} {when}")
            }
            Tally::DealtDamage => format!("the number of times {who} was dealt damage {when}"),
            Tally::PlayedFromElsewhere => format!(
                "the number of cards {who} played {when} from anywhere other than {} hand",
                self.possessive(players)
            ),
            Tally::PlayedFromExile => {
                format!("the number of cards {who} played from exile {when}")
            }
            Tally::Surveiled => format!("the number of times {who} surveilled {when}"),
            Tally::Scried => format!("the number of times {who} scried {when}"),
            Tally::ManaSpentOnSpells => {
                format!("the amount of mana {who} spent to cast spells {when}")
            }
            Tally::PermanentsSacrificed if players == Players::You => {
                format!("the number of permanents you've sacrificed {when}")
            }
            Tally::PermanentsSacrificed => {
                let sacrificed = has_done(you, span, "sacrificed", "sacrificed");
                format!("the number of permanents {who}{sacrificed} {when}")
            }
            Tally::SacrificedMatching(filter) => {
                let what = self
                    .noun(*filter, Kind::Permanent)
                    .some_of_each(Kind::Permanent);
                let sacrificed = has_done(you, span, "sacrificed", "sacrificed");
                format!("the number of {what} {who}{sacrificed} {when}")
            }
            Tally::CardsLeftGraveyard => format!(
                "the number of cards that left {} graveyard {when}",
                self.possessive(players)
            ),
            Tally::CreaturesExiled => {
                let whose = if players == Players::EachOpponent {
                    "your opponents'".to_owned()
                } else {
                    self.possessive(players)
                };
                format!("the number of creatures that were exiled under {whose} control {when}")
            }
            Tally::CardsPutIntoExile => self.exiled_amount(players, when),
            Tally::CountersRemoved(kind) => format!(
                "the number of {} counters removed from permanents {who} controlled {when}",
                kind.name()
            ),
            Tally::CreaturesLeft => self.left_amount("creatures", players, when),
            Tally::CardsDiscarded => format!("the number of cards {who} discarded {when}"),
            Tally::ExhaustActivations => {
                format!("the number of exhaust abilities {who} activated {when}")
            }
            Tally::PlaneswalkerLoyaltyActivations => {
                format!("the number of loyalty abilities of planeswalkers {who} activated {when}")
            }
            Tally::GraveyardActivations => {
                let activated = has_done(you, span, "activated", "activated");
                format!("the number of abilities of cards in a graveyard {who}{activated} {when}")
            }
            Tally::SearchedLibrary => format!(
                "the number of times {who} searched {} library {when}",
                self.possessive(players)
            ),
            Tally::NoncreatureDestroyedByOpponent => format!(
                "the number of noncreature permanents under {} control that were destroyed {when} by a spell or ability an opponent controlled",
                self.possessive(players)
            ),
            Tally::CreatureSpellCounteredByOpponent => format!(
                "the number of creature spells {who} cast {when} that were countered by a spell or ability an opponent controlled"
            ),
            Tally::CombatSourcesToPlayers => format!(
                "the number of creatures {who} controlled that dealt combat damage to a player {when}"
            ),
            Tally::DistinctCreaturesDealtDamageTo => {
                format!("the number of creatures that dealt damage to {who} {when}")
            }
            Tally::OpponentsAttacked => format!("the number of opponents {who} attacked {when}"),
            Tally::CreaturesEntered => self.entered_amount("creatures", players, when),
            Tally::ArtifactsEntered => self.entered_amount("artifacts", players, when),
            Tally::LandsEntered => self.entered_amount("lands", players, when),
            Tally::EnteredMatching(filter) => format!(
                "the number of {} that entered the battlefield under {} control {when}",
                self.noun(*filter, Kind::Permanent)
                    .some_of_each(Kind::Permanent),
                self.possessive(players)
            ),
        }
    }
}

/// The verb after a player for a tally, with the space or "'ve" before it: "you've drawn" of
/// this turn, which is still going on, and "you drew" or "that player drew" otherwise.
pub(in crate::render) fn has_done(you: bool, span: Span, past: &str, participle: &str) -> String {
    if you && span == Span::ThisTurn {
        format!("'ve {participle}")
    } else {
        format!(" {past}")
    }
}

/// "+1/+1 counters", or "counters" of every kind.
pub(in crate::render) fn counters_of(kind: Option<crate::CounterKind>) -> String {
    kind.map_or_else(
        || "counters".to_owned(),
        |kind| format!("{} counters", kind.name()),
    )
}

/// "This turn", "last turn", "this game".
pub(in crate::render) const fn span_words(span: Span) -> &'static str {
    match span {
        Span::ThisTurn => "this turn",
        Span::LastTurn => "last turn",
        Span::SinceYourLastTurn => "since your last turn",
        Span::LastOwnTurn => "during their last turn",
        Span::ThisGame => "this game",
    }
}

/// "The number of creatures that attacked this turn", "the number of sources you controlled
/// that dealt damage this turn".
fn remembered_amount(players: Players, tally: Tally, who: &str, when: &str) -> String {
    let (what, did) = if tally == Tally::DamageSources {
        ("sources", "dealt damage")
    } else {
        ("creatures", "attacked")
    };
    if players == Players::EachPlayer {
        format!("the number of {what} that {did} {when}")
    } else {
        format!("the number of {what} {who} controlled that {did} {when}")
    }
}
