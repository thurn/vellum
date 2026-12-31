//! What changed zones this turn: "three or more creature cards were put into graveyards from
//! anywhere this turn", "for each nontoken creature that died under your control this turn" and
//! "all permanent cards in your graveyard that were put there from the battlefield this turn".

use crate::effect::{Amount, Comparison, Objects, Players, PutOnto, Span, Tally, ZoneMoves};
use crate::filter::Filter;
use crate::ids::Zone;

use super::Ctx;
use super::filters::{Kind, Noun};
use super::words::how_many;

impl Ctx {
    /// What `moves` counts: permanents, tokens among them, where they left the battlefield, or
    /// else cards, whose filter leaves out tokens.
    fn what_moved(&mut self, moves: ZoneMoves) -> (Noun, Kind) {
        let mut noun = self.noun(*moves.filter, Kind::Permanent);
        let cards = moves.from != Some(Zone::Battlefield) && noun.take_nontoken();
        (
            noun,
            if cards {
                Kind::Card(None)
            } else {
                Kind::Permanent
            },
        )
    }

    /// "Return to your hand all creature cards in your graveyard that were put there from the
    /// battlefield this turn", "return to the battlefield target creature card in your graveyard
    /// that was put there from the battlefield this turn": where the cards go comes before them,
    /// since what is said of them is long.
    pub(super) fn returns_what_was_put_there(
        &mut self,
        objects: Objects,
        to: &str,
    ) -> Option<String> {
        let what = match objects {
            Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: Players::You,
                filter,
            } if filter.says_put_there() => {
                format!("all {}", self.objects(objects))
            }
            Objects::Target(spec)
                if self.own_graveyard_target(objects)
                    && (self.targets.get(spec.index()))
                        .is_some_and(|target| target.filter.says_put_there()) =>
            {
                self.objects(objects)
            }
            _ => return None,
        };
        Some(self.clause(Players::You, ("return", "returns"), |_| {
            format!("{to} {what}")
        }))
    }

    /// "Put onto the battlefield under your control all creature cards in all graveyards that were
    /// put there from the battlefield this turn" (Thrilling Encore). Or "return to the battlefield
    /// tapped all artifact cards in your graveyard that were put there", or the card a permanent that
    /// died became ([`Ctx::puts_the_dead_card`]).
    pub(super) fn puts_what_was_put_there(&mut self, onto: &PutOnto) -> Option<String> {
        let tapped = PutOnto {
            tapped: true,
            ..crate::effect::build::onto_battlefield(onto.objects)
        };
        if *onto == tapped {
            return self.returns_what_was_put_there(onto.objects, "to the battlefield tapped");
        }
        let plain = !onto.tapped
            && onto.attacking.is_none()
            && onto.counters.is_empty()
            && onto.changed.is_empty();
        if !plain {
            return None;
        }
        if let Some(said) = self.puts_the_dead_card(onto) {
            return Some(said);
        }
        let (Some(player), Objects::All { zone, filter }) = (onto.under, onto.objects) else {
            return None;
        };
        if !filter.says_put_there() {
            return None;
        }
        let control = self.possessive(player);
        let what = self.all_objects(zone, filter);
        Some(format!(
            "put onto the battlefield under {control} control {what}"
        ))
    }

    /// "Put that card onto the battlefield under your control", of the card a permanent that died
    /// became, where its card says so ([`crate::Wording::says_put_onto`]).
    fn puts_the_dead_card(&mut self, onto: &PutOnto) -> Option<String> {
        let marked = (self.wording).is_some_and(|wording| wording.names_put_onto());
        let dead = marked && onto.objects == Objects::TriggeredOnIn(Zone::Graveyard)
            || onto.objects == Objects::DiedThisTurnDamagedByThis;
        if !dead {
            return None;
        }
        let control = self.possessive(onto.under?);
        let rest = format!(" onto the battlefield under {control} control");
        Some(self.acts(("put", "puts"), onto.objects, &rest))
    }

    /// Where `moves` puts what it counts, from where: "your graveyard from the battlefield",
    /// "target player's graveyard from their library", "graveyards from anywhere". `one` is
    /// whether a single object went there, into "a graveyard" of any player.
    fn moved_where(&mut self, players: Players, moves: ZoneMoves, one: bool) -> String {
        let zone = if moves.to == Zone::Hand {
            "hand"
        } else {
            "graveyard"
        };
        let every = players == Players::EachPlayer;
        let into = match (every, one) {
            (true, true) => format!("a {zone}"),
            (true, false) => format!("{zone}s"),
            (false, _) => format!("{} {zone}", self.possessive(players)),
        };
        // A card goes to a graveyard from its owner's own library or hand.
        let own = match moves.from {
            Some(Zone::Library) if !every => Some("library"),
            Some(Zone::Hand) if !every => Some("hand"),
            _ => None,
        };
        match own {
            Some(own) if players == Players::You => format!("{into} from your {own}"),
            Some(own) => format!("{into} from their {own}"),
            None => format!("{into} from {}", origin(moves)),
        }
    }

    /// "Under your control", with a space before it, of the players a count is for, or nothing
    /// for every player.
    fn moved_under(&mut self, players: Players) -> String {
        if players == Players::EachPlayer {
            String::new()
        } else {
            format!(" under {} control", self.possessive(players))
        }
    }

    /// "Left your graveyard", "left a graveyard", of what [`ZoneMoves::left_graveyard`] counts.
    fn left_whose_graveyard(&mut self, players: Players) -> String {
        if players == Players::EachPlayer {
            "left a graveyard".to_owned()
        } else {
            format!("left {} graveyard", self.possessive(players))
        }
    }

    /// "The number of Zubera that died this turn", "the number of artifacts that were put into
    /// graveyards from the battlefield this turn".
    pub(super) fn moves_amount(
        &mut self,
        players: Players,
        moves: ZoneMoves,
        when: &str,
    ) -> String {
        let (noun, kind) = self.what_moved(moves);
        let what = noun.some_of_each(kind);
        if moves.is_from_graveyard() {
            let left = self.left_whose_graveyard(players);
            return format!("the number of {what} that {left} {when}");
        }
        if moves.controlled {
            let under = self.moved_under(players);
            return format!("the number of {what} that died{under} {when}");
        }
        let place = self.moved_where(players, moves, false);
        format!("the number of {what} that were put into {place} {when}")
    }

    /// "The number of cards that were put into your graveyard from your hand or library this turn":
    /// the sum of two counts of the same cards of one player, each from a zone of theirs (Welcome
    /// the Dead). `None` for any other two amounts.
    pub(super) fn moves_from_either(&mut self, a: Amount, b: Amount) -> Option<String> {
        let (
            Amount::Tally(players, Tally::ZoneMoves(first), Span::ThisTurn),
            Amount::Tally(others, Tally::ZoneMoves(second), Span::ThisTurn),
        ) = (a, b)
        else {
            return None;
        };
        let own = |moves: ZoneMoves| match moves.from {
            Some(Zone::Library) => Some("library"),
            Some(Zone::Hand) => Some("hand"),
            _ => None,
        };
        let (one, other) = (own(first)?, own(second)?);
        let alike = ZoneMoves {
            from: first.from,
            ..second
        } == first;
        if players != others || players == Players::EachPlayer || !alike {
            return None;
        }
        let (noun, kind) = self.what_moved(first);
        let what = noun.some_of_each(kind);
        let place = self.moved_where(players, first, false);
        let place = place.strip_suffix(one)?;
        Some(format!(
            "the number of {what} that were put into {place}{one} or {other} this turn"
        ))
    }

    /// One of what `moves` counts, after "for each": "Zubera that died this turn", "nontoken
    /// creature put into your graveyard from the battlefield this turn".
    pub(super) fn moved_one(&mut self, players: Players, moves: ZoneMoves, when: &str) -> String {
        let (noun, kind) = self.what_moved(moves);
        let what = noun.singular_counted(kind);
        if moves.is_from_graveyard() {
            let left = self.left_whose_graveyard(players);
            return format!("{what} that {left} {when}");
        }
        if moves.controlled {
            let under = self.moved_under(players);
            return format!("{what} that died{under} {when}");
        }
        let place = self.moved_where(players, moves, true);
        format!("{what} put into {place} {when}")
    }

    /// "2 life for each Zubera that died this turn" (Silent-Chant Zubera).
    pub(super) fn for_each_moved(
        &mut self,
        n: u8,
        unit: &str,
        players: Players,
        moves: ZoneMoves,
    ) -> String {
        let one = self.moved_one(players, moves, "this turn");
        format!("{n} {unit} for each {one}")
    }

    /// The count of `moves` for the players compared with `n`: "a non-Skeleton creature died under
    /// your control this turn", "three or more creature cards were put into graveyards from
    /// anywhere this turn", "a permanent was put into your hand from the battlefield this turn".
    pub(super) fn moves_compared(
        &mut self,
        players: Players,
        moves: ZoneMoves,
        when: &str,
        comparison: Comparison,
        n: u8,
    ) -> String {
        let (noun, kind) = self.what_moved(moves);
        let (what, one) = match (comparison, n) {
            (Comparison::AtLeast, 1) | (Comparison::MoreThan, 0) => (noun.indefinite(kind), true),
            (Comparison::Equal | Comparison::AtMost, 0) | (Comparison::LessThan, 1) => {
                (format!("no {}", noun.plural(kind)), false)
            }
            _ => (
                format!("{} {}", how_many(comparison, n), noun.some_of_each(kind)),
                false,
            ),
        };
        if moves.is_from_graveyard() {
            let left = self.left_whose_graveyard(players);
            return format!("{what} {left} {when}");
        }
        if moves.controlled {
            let under = self.moved_under(players);
            return format!("{what} died{under} {when}");
        }
        // A singular condition on a permanent with a counter can leave its origin implicit.
        // Bare types and "a permanent" spell out where the object came from.
        if players == Players::EachPlayer
            && one
            && moves.to == Zone::Graveyard
            && moves.from == Some(Zone::Battlefield)
            && matches!(*moves.filter, Filter::WithCounter(_))
        {
            return format!("{what} was put into a graveyard {when}");
        }
        let place = self.moved_where(players, moves, one);
        let were = if one { "was" } else { "were" };
        format!("{what} {were} put into {place} {when}")
    }

    /// "An opponent had three or more cards put into their graveyard from anywhere this turn":
    /// the most `moves` any one of `who` ("a player" or "an opponent") had, compared with `n`.
    pub(super) fn most_moves_compared(
        &mut self,
        who: &str,
        moves: ZoneMoves,
        when: &str,
        comparison: Comparison,
        n: u8,
    ) -> String {
        let (noun, kind) = self.what_moved(moves);
        let what = format!("{} {}", how_many(comparison, n), noun.some_of_each(kind));
        if moves.is_from_graveyard() {
            return format!("{who} had {what} leave their graveyard {when}");
        }
        if moves.controlled {
            return format!("{who} had {what} die under their control {when}");
        }
        let zone = if moves.to == Zone::Hand {
            "hand"
        } else {
            "graveyard"
        };
        let from = match moves.from {
            Some(Zone::Library) => "their library",
            Some(Zone::Hand) => "their hand",
            _ => origin(moves),
        };
        format!("{who} had {what} put into their {zone} from {from} {when}")
    }
}

/// The zone that what `moves` counts left: "the battlefield", "anywhere", "anywhere other than the
/// battlefield".
fn origin(moves: ZoneMoves) -> &'static str {
    if moves.elsewhere {
        "anywhere other than the battlefield"
    } else {
        from_where(moves.from)
    }
}

/// What is said of cards that you discarded this turn ([`Filter::DiscardedByYouThisTurn`]).
pub(super) const DISCARDED: &str = "that you cycled or discarded this turn";

/// Suffix for [`Filter::GraveArrival`] outside a graveyard phrase.
pub(super) const fn grave_arrival_suffix(arrival: vellum_card::GraveArrival) -> &'static str {
    match arrival {
        vellum_card::GraveArrival::Surveilled => "you've surveilled this turn",
        vellum_card::GraveArrival::Milled => "that was milled this turn",
        vellum_card::GraveArrival::DiscardedOrFromLibrary => {
            "that was discarded or put into a graveyard from a library this turn"
        }
    }
}

/// Not put into the graveyard from the battlefield this turn.
const NOT_FROM_BATTLEFIELD: Filter = Filter::Not(&Filter::PutIntoGraveyardThisTurn {
    from: Some(Zone::Battlefield),
});

/// "That was put there from the battlefield this turn", or "that were" of several, after the
/// graveyard the cards `filter` accepts are in, where it says so
/// ([`Filter::PutIntoGraveyardThisTurn`]). Or "that wasn't put there this combat"
/// ([`Filter::PutIntoGraveyardThisCombat`]).
pub(super) fn put_there(filter: Filter, several: bool) -> Option<String> {
    let were = if several { "were" } else { "was" };
    if filter.requires(Filter::Not(&Filter::PutIntoGraveyardThisCombat)) {
        return Some(format!("that {were}n't put there this combat"));
    }
    if filter.requires(Filter::PutIntoGraveyardThisCombat) {
        return Some(format!("that {were} put there this combat"));
    }
    if filter.requires(Filter::DiscardedByYouThisTurn) {
        return Some(DISCARDED.to_owned());
    }
    if filter.requires(Filter::GraveArrival(vellum_card::GraveArrival::Surveilled)) {
        return Some("you've surveilled this turn".to_owned());
    }
    if filter.requires(Filter::GraveArrival(vellum_card::GraveArrival::Milled)) {
        return Some(format!("that {were} milled this turn"));
    }
    if filter.requires(Filter::GraveArrival(
        vellum_card::GraveArrival::DiscardedOrFromLibrary,
    )) {
        return Some(format!(
            "that {were} discarded or put there from a library this turn"
        ));
    }
    // "From anywhere other than the battlefield": this turn, and not from there.
    if filter.requires(Filter::PutIntoGraveyardThisTurn { from: None })
        && filter.requires(NOT_FROM_BATTLEFIELD)
    {
        return Some(format!(
            "that {were} put there from anywhere other than the battlefield this turn"
        ));
    }
    let from = match filter.put_there_from()? {
        // The graveyard before it says whose library it was.
        Some(Zone::Library) if filter.requires(Filter::Whose(&Players::You)) => "your library",
        Some(Zone::Library) => "their library",
        other => from_where(other),
    };
    Some(format!("that {were} put there from {from} this turn"))
}

/// "Anywhere", "the battlefield", "a library": where a card put into a graveyard came from.
pub(super) const fn from_where(from: Option<Zone>) -> &'static str {
    match from {
        None | Some(Zone::Nowhere | Zone::Merged | Zone::Outside) => "anywhere",
        Some(Zone::Battlefield) => "the battlefield",
        Some(Zone::Stack) => "the stack",
        Some(Zone::Library) => "a library",
        Some(Zone::Hand) => "a hand",
        Some(Zone::Graveyard) => "a graveyard",
        Some(Zone::Exile) => "exile",
        Some(Zone::Command) => "the command zone",
        Some(Zone::Ante) => "the ante",
    }
}
