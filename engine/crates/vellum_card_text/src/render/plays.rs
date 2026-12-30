//! Templates for the static abilities that let a player play cards from another zone: "you may
//! cast artifact spells from your graveyard by paying 3 life in addition to paying their other
//! costs", "you may play cards from your graveyard", "you may play the top card of your library".

use super::Ctx;
use super::abilities::sentences;
use super::filters::{Kind, names_noncreatures};
use super::words::{is_it, list, with_article};
use crate::CounterKind;
use crate::ability::{Ability, EachTurnCast, EachTurnSays};
use crate::continuous::{Governed, LinkedCast, Modification, RuleChange, When};
use crate::cost::{Cost, CostPart};
use crate::effect::{Amount, Condition, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::mana::ManaCost;

/// How a permission for `cards`, said as `what`, that states no other duration lasts: what goes before
/// the clause, how the clause names the cards, and what goes after it.
pub(super) fn permitted_while_exiled(cards: Objects, what: String) -> (String, String, String) {
    // "You may play the exiled cards for as long as they remain exiled."
    if what == "them" && cards == Objects::Those {
        return (
            String::new(),
            "the exiled cards".to_owned(),
            " for as long as they remain exiled".to_owned(),
        );
    }
    // "You may cast this card for as long as it remains exiled."
    if cards == Objects::ThisIn(Zone::Exile) {
        let kept = " for as long as it remains exiled".to_owned();
        return (String::new(), what, kept);
    }
    let card = if is_it(&what) {
        "that card".to_owned()
    } else {
        what
    };
    (
        format!("for as long as {card} remains exiled, "),
        "it".to_owned(),
        String::new(),
    )
}

/// ". If you cast a creature spell this way, that creature enters with an additional +1/+1 counter on
/// it" ([`Governed::CastTopWithCounter`]).
pub(super) fn with_added_counter(kind: CounterKind) -> String {
    format!(
        ". If you cast a creature spell this way, that creature enters with an additional {} \
         counter on it",
        kind.name()
    )
}

impl Ctx {
    /// "You may play lands from among those cards for as long as they remain exiled."
    pub(super) fn lands_from_among_them(
        &mut self,
        player: Players,
        cards: Objects,
        duration: crate::Duration,
        terms: crate::CastTerms,
    ) -> Option<String> {
        if terms != crate::CastTerms::PLAIN.lands_alone()
            || cards != Objects::Those
            || duration != crate::Duration::Indefinite
        {
            return None;
        }
        self.may = true;
        Some(self.clause(player, ("play", "plays"), |_| {
            "lands from among those cards for as long as they remain exiled".to_owned()
        }))
    }

    /// The permission follows the particular card the first instruction exiled.
    pub(super) fn play_linked_top(effects: &[crate::Effect]) -> Option<Vec<String>> {
        use crate::Effect;
        let [
            Effect::ExileLinked(Objects::LibraryTop {
                players: Players::You,
                count: Amount::Fixed(1),
            }),
            Effect::PermitCast {
                player: Players::You,
                cards: Objects::Those,
                duration: crate::Duration::Indefinite,
                terms,
            },
        ] = effects
        else {
            return None;
        };
        (*terms == crate::CastTerms::PLAIN.played()).then(|| {
            vec![
                "exile the top card of your library".to_owned(),
                "you may play that card for as long as it remains exiled".to_owned(),
            ]
        })
    }

    /// "Once during each of your turns, you may play a land from your graveyard or cast a [spell]
    /// from your graveyard. If you do, it gains [abilities]"
    /// ([`Ability::play_from_graveyard_each_turn`]). With `outside`, "you may play a [card] you own from
    /// outside the game or from your graveyard"
    /// ([`Ability::play_from_graveyard_or_outside_each_turn`]).
    /// With `lands`, only those may be played
    /// ([`Ability::play_matching_from_graveyard_each_turn`]).
    pub(super) fn graveyard_play(
        &mut self,
        play: &crate::GraveyardPlay,
        lands: Option<&Filter>,
        outside: bool,
    ) -> String {
        if outside {
            let kind = Kind::Card(None);
            let card = with_article(&self.noun(play.spells, kind).singular(kind));
            return format!(
                "once during each of your turns, you may play {card} you own from outside the game \
                 or from your graveyard"
            );
        }
        let noun = self.noun(play.spells, Kind::Spell).singular(Kind::Spell);
        let spell = with_article(&noun);
        let land = lands.map_or_else(
            || "a land from your graveyard".to_owned(),
            |&lands| {
                let kind = Kind::Card(None);
                let lands = self
                    .noun(lands, kind)
                    .singular(kind)
                    .replacen(" card", " land", 1);
                with_article(&lands)
            },
        );
        let line = format!(
            "once during each of your turns, you may play {land} or cast {spell} from your graveyard"
        );
        // Nothing says what kind of permanent the card becomes.
        let this = std::mem::replace(&mut self.this, "this permanent".to_owned());
        let previous = std::mem::replace(&mut self.granted_to_any_permanent, true);
        let mut gains = Vec::new();
        for modification in play.changed {
            if let Modification::Grant(ix) = *modification {
                gains.push(self.granted(ix));
            }
        }
        self.granted_to_any_permanent = previous;
        self.this = this;
        if gains.is_empty() {
            line
        } else {
            format!("{line}. If you do, it gains {}", list(&gains, "and"))
        }
    }

    /// Renders any graveyard-casting rule change (`CastFromGraveyard`, `CastOnceFromGraveyard`, or
    /// `CastFromAnyGraveyard`).
    pub(super) fn cast_from_graveyard_rule(&mut self, players: Players, what: Governed) -> String {
        if let Governed::CastFromGraveyard {
            spells,
            parts,
            enters_with,
        } = what
        {
            self.cast_from_graveyard(players, spells, parts, enters_with)
        } else if let Governed::CastOnceFromGraveyard {
            spells,
            enters_with,
            changed,
        } = what
        {
            self.cast_once_from_graveyard(players, spells, enters_with, changed)
        } else if let Governed::CastFromOwnGraveyardExiling(spells) = what {
            let text = self.cast_from_graveyard(players, spells, &[], None);
            let whose = self.possessive(players);
            format!(
                "{text}. If a spell cast this way would be put into {whose} graveyard, exile it instead"
            )
        } else if let Governed::CastTopOfOwnGraveyardExiling(spells) = what {
            let who = self.player(players);
            let whose = self.possessive(players);
            let noun = self.noun(spells, Kind::Spell).every(Kind::Spell, true);
            format!(
                "{who} may cast {noun} from the top of {whose} graveyard. If a spell cast this way \
                 would be put into a graveyard, exile it instead"
            )
        } else if let Governed::CastFromGraveyardForLife(spells) = what {
            let text = self.cast_from_graveyard(players, spells, &[], None);
            format!(
                "{text}. If you cast a spell this way, you pay life equal to its mana value rather than paying its mana cost"
            )
        } else if let Governed::CastFromAnyGraveyard {
            spells,
            exiled_instead,
        } = what
        {
            self.cast_from_any_graveyard(players, spells, exiled_instead)
        } else {
            unreachable!("a graveyard-casting rule change")
        }
    }

    /// "Once during each of your turns, you may cast an artifact creature spell from your graveyard. If
    /// you cast a spell this way, that artifact creature enters with a finality counter on it"
    /// ([`Ability::cast_from_graveyard_each_turn_entering`]), or its first sentence alone
    /// ([`Ability::cast_from_graveyard_each_turn`]). Or that it "enters tapped", or that it is cast
    /// "from among cards in your graveyard that were put there ... this turn" ([`EachTurnSays`]).
    pub(super) fn cast_from_graveyard_each_turn(
        &mut self,
        spells: Filter,
        says: EachTurnSays,
    ) -> String {
        let spell = with_article(&self.noun(spells, Kind::Spell).singular(Kind::Spell));
        let may = format!("once during each of your turns, you may cast {spell} from");
        let enters = match says {
            EachTurnSays::Nothing => return format!("{may} your graveyard"),
            EachTurnSays::Among(cards) => {
                let kind = Kind::Card(Some(Zone::Graveyard));
                let noun = self.noun(*cards, kind).plural(kind);
                let there = super::zone_moves::put_there(*cards, true)
                    .map_or_else(String::new, |there| format!(" {there}"));
                return format!("{may} among {noun} in your graveyard{there}");
            }
            EachTurnSays::EntersTapped => "tapped".to_owned(),
            EachTurnSays::EntersWith(kind) => {
                format!("with {} counter on it", with_article(kind.name()))
            }
        };
        let permanent = self.noun(spells, Kind::Permanent).singular(Kind::Permanent);
        format!(
            "{may} your graveyard. If you cast a spell this way, that {permanent} enters {enters}"
        )
    }

    /// "During each of your turns, you may play a land and cast a spell from among cards in graveyards
    /// that were put there from libraries this turn"
    /// ([`Ability::play_from_graveyards_each_turn_among`]).
    pub(super) fn play_among_graveyards(&mut self, among: &crate::EachTurnAmong) -> String {
        let spell = with_article(&self.noun(among.spells, Kind::Spell).singular(Kind::Spell));
        let kind = Kind::Card(Some(Zone::Graveyard));
        let cards = self.noun(among.cards, kind).plural(kind);
        // The cards of several graveyards came from several libraries.
        let there = super::zone_moves::put_there(among.cards, true)
            .map_or_else(String::new, |there| {
                format!(" {}", there.replace("their library", "libraries"))
            });
        format!(
            "during each of your turns, you may play a land and cast {spell} from among {cards} in \
             graveyards{there}"
        )
    }

    /// "You may cast artifact spells from your graveyard", with what a cast this way costs beside
    /// the spell's other costs and the counter its permanent enters with.
    pub(super) fn cast_from_graveyard(
        &mut self,
        players: Players,
        spells: Filter,
        parts: &'static [CostPart],
        enters_with: Option<CounterKind>,
    ) -> String {
        let who = self.player(players);
        let whose = self.possessive(players);
        let noun = self.noun(spells, Kind::Spell).every(Kind::Spell, true);
        let mut text = format!("{who} may cast {noun} from {whose} graveyard");
        if !parts.is_empty() {
            let paying = self.cost_gerunds(Cost::of(ManaCost::NONE, parts));
            text = format!(
                "{text} by {} in addition to paying their other costs",
                list(&paying, "and")
            );
        }
        if let Some(kind) = enters_with {
            let permanent = self.noun(spells, Kind::Permanent).singular(Kind::Permanent);
            let counter = with_article(kind.name());
            text = format!(
                "{text}. If {who} cast a spell this way, that {permanent} enters with {counter} \
                 counter on it"
            );
        }
        text
    }

    /// "X can't be greater than the number of players in the game." ([`Governed::SpellXAtMost`]).
    /// On a face with no {X}, the limit is the number its caster chooses: "As an additional
    /// cost to cast this spell, choose a number between 0 and 5."
    pub(super) fn x_limit(&mut self, max: &Amount) -> String {
        let chosen = self.face.is_some_and(|face| face.cost.x == 0);
        let max = self.amount(*max);
        if chosen {
            format!("as an additional cost to cast this spell, choose a number between 0 and {max}")
        } else {
            format!("X can't be greater than {max}")
        }
    }

    /// "You can't choose an untapped creature as this spell's target as you cast it."
    /// ([`Governed::CantTargetWhenCasting`]).
    pub(super) fn cast_target_limit(&mut self, refused: Filter) -> String {
        let noun = self.noun(refused, Kind::Permanent);
        let refused = noun.indefinite(Kind::Permanent);
        format!("you can't choose {refused} as this spell's target as you cast it")
    }

    /// "The number of players in the game" ([`Amount::PlayerCount`]).
    pub(super) fn player_count(&mut self, players: Players) -> String {
        if players == Players::EachPlayer {
            "the number of players in the game".to_owned()
        } else if let Players::WithNumber(crate::effect::NumberRank::Chose(place)) = players {
            self.count_with_answer(place)
        } else if let Players::VotingWithYou(_) = players {
            let (_, voters) = self.players_who(players, Condition::All(&[]));
            format!("the number of {voters}")
        } else {
            format!("the number of {}", self.player(players))
        }
    }

    /// "Once during each of your turns, you may play a land or cast a spell from among the cards
    /// exiled with this permanent without paying its mana cost"
    /// ([`Governed::PlayExiledFreeOnceOnYourTurn`]).
    pub(super) fn exiled_free(&mut self, who: &str, players: Players) -> String {
        format!(
            "once during each of {} turns, {who} may play a land or cast a spell from among the \
             cards exiled with {} without paying its mana cost",
            self.possessive(players),
            self.this
        )
    }

    /// "You may play cards exiled with Urianger Augurelt. Spells you cast this way cost {2} less to
    /// cast" ([`Governed::PlayExiledWithThisForLess`]).
    pub(super) fn exiled_for_less(&self, who: &str, less: u8) -> String {
        format!(
            "{who} may play cards exiled with {}. Spells {who} cast this way cost {{{less}}} less to \
             cast",
            self.this
        )
    }

    /// "You may play lands from among cards exiled with this enchantment." and, in a second
    /// paragraph, "You may cast spells from among cards exiled with this enchantment. You can't
    /// cast more than one spell this way each turn" ([`Governed::PlayLinkedOneSpellPerTurn`]).
    pub(super) fn exiled_one_spell(&mut self, who: &str) -> String {
        let (this, again) = (&self.this, super::words::capitalized(who));
        format!(
            "{who} may play lands from among cards exiled with {this}.\n{again} may cast spells from \
             among cards exiled with {this}. {again} can't cast more than one spell this way each \
             turn"
        )
    }

    /// "You may cast creature spells from among cards you own exiled with this creature by removing
    /// three counters from among creatures you control in addition to paying their other costs", or
    /// "Once each turn, you may cast a spell with mana value less than or equal to the number of
    /// creatures you control from among cards exiled with this creature this turn without paying its
    /// mana cost" ([`Governed::LinkedCast`]).
    pub(super) fn linked_cast(&mut self, who: &str, linked: &LinkedCast) -> String {
        let noun = self.noun(linked.filter, Kind::Spell);
        let (when, mut spells, its) = if linked.once {
            let one = with_article(&noun.singular(Kind::Spell));
            ("once each turn, ", one, "its")
        } else {
            ("", noun.every(Kind::Spell, true), "their")
        };
        if let Some(max) = linked.max {
            let max = self.amount(*max);
            spells = format!("{spells} with mana value less than or equal to {max}");
        }
        let own = if linked.own_only {
            format!(" {who} own")
        } else {
            String::new()
        };
        let mut text = format!(
            "{when}{who} may cast {spells} from among cards{own} exiled with {}",
            self.this
        );
        if linked.this_turn {
            text.push_str(" this turn");
        }
        if linked.free {
            let costs = if linked.once { "cost" } else { "costs" };
            text = format!("{text} without paying {its} mana {costs}");
        }
        if !linked.extra.is_empty() {
            let paying = self.cost_gerunds(Cost::of(ManaCost::NONE, linked.extra));
            let paying = list(&paying, "and");
            text = format!("{text} by {paying} in addition to paying {its} other costs");
        }
        text
    }

    /// "Each player may look at cards they exiled with this enchantment, and they may play lands and
    /// cast spells from among those cards" ([`Governed::PlayOwnExiledWithThis`]).
    pub(super) fn own_exiled(&self, who: &str, players: Players) -> String {
        let they = if players == Players::You {
            "you"
        } else {
            "they"
        };
        format!(
            "{who} may look at cards {they} exiled with {}, and {they} may play lands and cast \
             spells from among those cards",
            self.this
        )
    }

    /// "Each player may play lands and cast spells from among cards they exiled with this artifact
    /// this turn" ([`Governed::PlayOwnExiledThisTurn`]).
    pub(super) fn own_exiled_this_turn(&self, who: &str, players: Players) -> String {
        let they = if players == Players::You {
            "you"
        } else {
            "they"
        };
        format!(
            "{who} may play lands and cast spells from among cards {they} exiled with {} this turn",
            self.this
        )
    }

    /// "You may cast Dinosaur creature spells from among cards you own exiled with this creature. If
    /// you cast a spell this way, that creature enters with a finality counter on it"
    /// ([`Governed::CastOwnedExiledWithThis`]).
    pub(super) fn cast_owned_exiled(
        &mut self,
        who: &str,
        spells: Filter,
        enters_with: Option<(CounterKind, u8)>,
    ) -> String {
        let noun = self.noun(spells, Kind::Spell).every(Kind::Spell, true);
        let text = format!(
            "{who} may cast {noun} from among cards {who} own exiled with {}",
            self.this
        );
        let Some((kind, n)) = enters_with else {
            return text;
        };
        let permanent = if names_noncreatures(&spells) == Some(false) {
            "creature"
        } else {
            "permanent"
        };
        let one = format!("{} counter", kind.name());
        let counters = if n == 1 {
            with_article(&one)
        } else {
            self.count_of(Amount::Fixed(n), &one, &format!("{one}s"))
        };
        format!(
            "{text}. If {who} cast a spell this way, that {permanent} enters with {counters} on it"
        )
    }

    /// "You may cast a creature spell from your graveyard this turn. If you do, it enters with a
    /// finality counter on it and is a Vampire in addition to its other types"
    /// ([`Governed::CastOnceFromGraveyard`]).
    pub(super) fn cast_once_from_graveyard(
        &mut self,
        players: Players,
        spells: Filter,
        enters_with: Option<CounterKind>,
        changed: &[Modification],
    ) -> String {
        let who = self.player(players);
        let whose = self.possessive(players);
        let spell = with_article(&self.noun(spells, Kind::Spell).singular(Kind::Spell));
        let mut said = Vec::new();
        if let Some(kind) = enters_with {
            said.push(format!(
                "enters with {} counter on it",
                with_article(kind.name())
            ));
        }
        for modification in changed {
            let what = match *modification {
                Modification::AddSubtypeWord(word) => with_article(word.read(&self.words).name()),
                Modification::AddTypes(types) => super::words::a_types(types),
                _ => unreachable!("the definition check admits only added types"),
            };
            said.push(format!("is {what} in addition to its other types"));
        }
        let then = if said.is_empty() {
            String::new()
        } else {
            format!(". If {who} do, it {}", said.join(" and "))
        };
        format!("{who} may cast {spell} from {whose} graveyard this turn{then}")
    }

    /// "You may cast a creature spell from that player's graveyard this turn, and you may spend
    /// mana as though it were mana of any color to cast that spell"
    /// ([`Governed::CastOnceFromGraveyardOf`]).
    pub(super) fn cast_once_from_graveyard_of(
        &mut self,
        players: Players,
        player: Players,
        filter: Filter,
    ) -> String {
        let who = self.player(players);
        let whose = self.possessive(player);
        let spell = with_article(&self.noun(filter, Kind::Spell).singular(Kind::Spell));
        format!(
            "{who} may cast {spell} from {whose} graveyard this turn, and {who} may spend mana \
             as though it were mana of any color to cast that spell"
        )
    }

    /// "You may cast instant and sorcery spells from any graveyard. If a spell cast this way would
    /// be put into a graveyard, exile it instead" ([`Governed::CastFromAnyGraveyard`]).
    pub(super) fn cast_from_any_graveyard(
        &mut self,
        players: Players,
        spells: Filter,
        exiled_instead: bool,
    ) -> String {
        let who = self.player(players);
        let noun = self.noun(spells, Kind::Spell).every(Kind::Spell, true);
        let text = format!("{who} may cast {noun} from any graveyard");
        if exiled_instead {
            format!(
                "{text}. If a spell cast this way would be put into a graveyard, exile it instead"
            )
        } else {
            text
        }
    }

    /// A permission to cast from the top of a library that says more than which spells: once each
    /// turn, with haste, or for another cost.
    pub(super) fn cast_from_library_top_with_more(
        &mut self,
        players: Players,
        what: Governed,
    ) -> String {
        if let Governed::CastFromLibraryTopOnceEachTurn { spells } = what {
            self.cast_from_library_top_once_each_turn(players, spells)
        } else if let Governed::PlayFromLibraryTopOnceEachTurn { cards } = what {
            let (who, whose) = (self.player(players), self.possessive(players));
            let spell = with_article(&self.noun(cards, Kind::Spell).singular(Kind::Spell));
            let land = spell.replacen("spell", "land", 1);
            format!(
                "once each turn, {who} may play {land} or cast {spell} from the top of {whose} library"
            )
        } else if let Governed::CastFromLibraryTopWithHaste(spells) = what {
            self.cast_from_library_top_with_haste(players, spells)
        } else if let Governed::CastFromLibraryTopWithParts { spells, parts } = what {
            self.cast_from_library_top_with_parts(players, spells, parts)
        } else {
            unreachable!("a permission to cast from the top of a library that says more")
        }
    }

    /// "Once each turn, you may cast a creature spell with power 2 or less from the top of your
    /// library" ([`Governed::CastFromLibraryTopOnceEachTurn`]), or "you may cast a spell from the
    /// top of your library if it shares a card type with a card exiled with this creature".
    fn cast_from_library_top_once_each_turn(&mut self, players: Players, spells: Filter) -> String {
        let who = self.player(players);
        let whose = self.possessive(players);
        if let Filter::SharesCardTypeWith(objects) = spells {
            let one = self.one_of(*objects);
            return format!(
                "once each turn, {who} may cast a spell from the top of {whose} library if it \
                 shares a card type with {one}"
            );
        }
        let spell = with_article(&self.noun(spells, Kind::Spell).singular(Kind::Spell));
        format!("once each turn, {who} may cast {spell} from the top of {whose} library")
    }

    /// "You may cast creature spells with power 4 or greater from the top of your library. If you cast
    /// a creature spell this way, it gains haste until end of turn"
    /// ([`Governed::CastFromLibraryTopWithHaste`]).
    fn cast_from_library_top_with_haste(&mut self, players: Players, spells: Filter) -> String {
        let text = self.cast_from_library_top(players, spells, false);
        let who = self.player(players);
        format!("{text}. If {who} cast a creature spell this way, it gains haste until end of turn")
    }

    /// "You may cast spells from the top of your library by removing a counter from a creature you
    /// control in addition to paying their other costs" ([`Governed::CastFromLibraryTopWithParts`]).
    fn cast_from_library_top_with_parts(
        &mut self,
        players: Players,
        spells: Filter,
        parts: &'static [CostPart],
    ) -> String {
        let text = self.cast_from_library_top(players, spells, false);
        let paying = self.cost_gerunds(Cost::of(ManaCost::NONE, parts));
        format!(
            "{text} by {} in addition to paying their other costs",
            list(&paying, "and")
        )
    }

    /// "Once during each of your turns, you may cast an instant or sorcery spell from your graveyard
    /// by sacrificing a creature in addition to paying its other costs. If a spell cast this way
    /// would be put into your graveyard, exile it instead"
    /// ([`Ability::cast_from_graveyard_each_turn_paying`]), or without "by [paying] ..." where it asks
    /// for nothing.
    pub(super) fn cast_from_graveyard_each_turn_paying(&mut self, terms: &EachTurnCast) -> String {
        let spell = with_article(&self.noun(terms.spells, Kind::Spell).singular(Kind::Spell));
        let paying = if terms.parts.is_empty() {
            String::new()
        } else {
            let paying = self.cost_gerunds(Cost::of(ManaCost::NONE, terms.parts));
            format!(
                " by {} in addition to paying its other costs",
                list(&paying, "and")
            )
        };
        let exiled = if terms.exiled_instead {
            ". If a spell cast this way would be put into your graveyard, exile it instead"
        } else {
            ""
        };
        format!(
            "once during each of your turns, you may cast {spell} from your graveyard{paying}{exiled}"
        )
    }

    /// "You may play cards you don't own with stash counters on them from exile, and mana of any type
    /// can be spent to cast those spells" ([`Governed::PlayFromExile`]).
    pub(super) fn play_from_exile(&mut self, who: &str, cards: Filter, any_mana: bool) -> String {
        let kind = Kind::Card(None);
        let cards = self.noun(cards, kind).plural(kind);
        let mana = if any_mana {
            ", and mana of any type can be spent to cast those spells"
        } else {
            ""
        };
        format!("{who} may play {cards} from exile{mana}")
    }

    /// "You may cast spells from among cards in exile your opponents own with ice counters on them,
    /// and you may spend mana from snow sources as though it were mana of any color to cast those
    /// spells" ([`Governed::CastFromExile`]).
    pub(super) fn cast_from_exile(
        &mut self,
        who: &str,
        cards: Filter,
        snow_as_any_color: bool,
    ) -> String {
        let kind = Kind::Card(None);
        let cards = self.noun(cards, kind).plural(kind);
        let cards = cards.replacen("cards", "cards in exile", 1);
        let mana = if snow_as_any_color {
            ", and you may spend mana from snow sources as though it were mana of any color to \
             cast those spells"
        } else {
            ""
        };
        format!("{who} may cast spells from among {cards}{mana}")
    }

    /// "Once each turn, you may play a card from exile with a collection counter on it if it was
    /// exiled by an ability you controlled, and you may spend mana as though it were mana of any
    /// color to cast it" ([`Governed::PlayFromExileOnceEachTurn`]).
    pub(super) fn play_from_exile_once_each_turn(
        &mut self,
        who: &str,
        cards: Filter,
        any_color: bool,
    ) -> String {
        let kind = Kind::Card(None);
        let card = with_article(&self.noun(cards, kind).singular(kind));
        let card = card.replacen("card", "card from exile", 1);
        let mana = if any_color {
            ", and you may spend mana as though it were mana of any color to cast it"
        } else {
            ""
        };
        format!(
            "once each turn, {who} may play {card} if it was exiled by an ability you \
             controlled{mana}"
        )
    }

    /// "You may play lands and cast noncreature spells from among cards you exiled that have fetch
    /// counters on them, and you may spend mana as though it were mana of any color to cast those
    /// spells" ([`Governed::PlayFromYourExile`]).
    pub(super) fn play_from_your_exile(
        &mut self,
        who: &str,
        cards: Filter,
        spells: Filter,
    ) -> String {
        let spells = self.noun(spells, Kind::Spell).plural(Kind::Spell);
        let kind = Kind::Card(None);
        let cards = self.noun(cards, kind).plural(kind);
        let cards = cards.replacen("cards with ", &format!("cards {who} exiled that have "), 1);
        format!(
            "{who} may play lands and cast {spells} from among {cards}, and {who} may spend mana \
             as though it were mana of any color to cast those spells"
        )
    }

    /// The lands a permission to play them from another zone names: "lands", "historic lands".
    pub(super) fn played_lands(&mut self, what: Governed) -> String {
        if let Governed::PlayMatchingLandsFrom {
            lands: Filter::SubtypeWord(word),
            ..
        } = what
        {
            // "You may play Desert lands from your graveyard."
            format!("{} lands", word.read(&self.words).name())
        } else if let Governed::PlayMatchingLandsFrom { lands, .. } = what {
            let mut noun = self.noun(lands, Kind::Permanent);
            noun.kind_or_adjective(vec!["land".to_owned()]);
            noun.plural(Kind::Permanent)
        } else {
            "lands".to_owned()
        }
    }

    /// A permission to play lands from a zone and one to cast every spell from there, under one
    /// condition, said together: "During your turn, you may play cards from your graveyard.", "As
    /// long as this Vehicle attacked this turn, you may play the top card of your library." To
    /// play a card is to play it as a land or to cast it as a spell (see
    /// [CR 701.18a](https://yawgatog.com/resources/magic-rules/#R70118a)).
    pub(super) fn plays_from_zone(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        let of = |ability: &Ability| match *ability.rule()? {
            RuleChange {
                players: Players::You,
                what,
                when: When::AsUsual,
            } => Some(what),
            _ => None,
        };
        let played = match (of(before)?, of(ability)?) {
            (
                Governed::PlayMatchingLandsFrom {
                    zone: Zone::Graveyard,
                    lands: Filter::GraveArrival(vellum_card::GraveArrival::Surveilled),
                },
                Governed::CastFromGraveyardForLife(Filter::GraveArrival(
                    vellum_card::GraveArrival::Surveilled,
                )),
            ) => "lands and cast spells from among cards in your graveyard you've surveilled this turn. If you cast a spell this way, you pay life equal to its mana value rather than paying its mana cost".to_owned(),
            (
                Governed::PlayLandsFrom(Zone::Graveyard),
                Governed::CastFromGraveyard {
                    spells: Filter::Any,
                    parts: [],
                    enters_with: None,
                },
            ) => "cards from your graveyard".to_owned(),
            (
                Governed::PlayLandsFrom(Zone::Library),
                Governed::CastFromLibraryTop {
                    spells: Filter::Any,
                    pay_life: false,
                },
            ) => "the top card of your library".to_owned(),
            // "You may play lands and cast Bird spells from the top of your library."
            (
                Governed::PlayLandsFrom(Zone::Library),
                Governed::CastFromLibraryTop {
                    spells,
                    pay_life: false,
                },
            ) => {
                let spells = self.noun(spells, Kind::Spell).plural(Kind::Spell);
                format!("lands and cast {spells} from the top of your library")
            }
            // "You may play historic lands and cast historic spells from the top of your library."
            (
                lands @ Governed::PlayMatchingLandsFrom {
                    zone: Zone::Library,
                    ..
                },
                Governed::CastFromLibraryTop {
                    spells,
                    pay_life: false,
                },
            ) => {
                let lands = self.played_lands(lands);
                let spells = self.noun(spells, Kind::Spell).plural(Kind::Spell);
                format!("{lands} and cast {spells} from the top of your library")
            }
            _ => return None,
        };
        if before.condition() != ability.condition() {
            return None;
        }
        let text = format!("you may play {played}");
        let clause = self.under_condition(ability, text);
        Some(sentences(&[clause]))
    }

    /// "You may play cards exiled with this Class, and you may spend mana as though it were mana of
    /// any color to cast those spells.", and "you may look at the top card of their library any
    /// time, you may play the top card of their library, and you may spend mana as though it were
    /// mana of any color to cast spells this way."
    pub(super) fn plays_for_any_color(&mut self, who: &str, what: Governed) -> String {
        const ANY_COLOR: &str = "may spend mana as though it were mana of any color to cast";
        let Governed::PlayOpponentLibraryTop {
            opponent,
            any_color,
        } = what
        else {
            return format!(
                "{who} may play cards exiled with {}, and {who} {ANY_COLOR} those spells",
                self.this
            );
        };
        let whose = self.possessive(opponent);
        let mana = if any_color {
            format!(", and {who} {ANY_COLOR} spells this way")
        } else {
            String::new()
        };
        format!(
            "{who} may look at the top card of {whose} library any time, {who} may play the top \
             card of their library{mana}"
        )
    }
}

/// "During each player's turn, that player may cast a spell from among the cards they don't own
/// exiled with this creature, and mana of any type can be spent to cast it"
/// ([`Governed::OneForeignCastFromLinkedExile`]).
pub(super) fn one_foreign_exiled(this: &str) -> String {
    format!(
        "during each player's turn, that player may cast a spell from among the cards they don't \
         own exiled with {this}, and mana of any type can be spent to cast it"
    )
}

/// "During each player's turn, that player may play a land or cast a spell from among cards exiled
/// with this enchantment, and they may spend mana as though it were mana of any color to cast that
/// spell" ([`Governed::LinkedPlayOnOwnTurn`]).
pub(super) fn one_linked_play(this: &str) -> String {
    format!(
        "during each player's turn, that player may play a land or cast a spell from among cards \
         exiled with {this}, and they may spend mana as though it were mana of any color to cast \
         that spell"
    )
}
