//! Templates for the static abilities that let a player play cards from another zone: "you may
//! cast artifact spells from your graveyard by paying 3 life in addition to paying their other
//! costs", "you may play cards from your graveyard", "you may play the top card of your library".

use super::Ctx;
use super::abilities::sentences;
use super::filters::{Kind, names_noncreatures};
use super::words::{list, with_article};
use crate::CounterKind;
use crate::ability::Ability;
use crate::continuous::{Governed, Modification, RuleChange, When};
use crate::cost::{Cost, CostPart};
use crate::effect::{Amount, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::mana::ManaCost;

/// What an ability calls the permanent it is on, where that may be of any permanent type.
pub(super) const ANY_PERMANENT: &str = "this permanent";

impl Ctx {
    /// "Once during each of your turns, you may play a land from your graveyard or cast a [spell]
    /// from your graveyard. If you do, it gains [abilities]"
    /// ([`Ability::play_from_graveyard_each_turn`]).
    pub(super) fn graveyard_play(&mut self, play: &crate::GraveyardPlay) -> String {
        let noun = self.noun(play.spells, Kind::Spell).singular(Kind::Spell);
        let line = format!(
            "once during each of your turns, you may play a land from your graveyard or cast {} \
             from your graveyard",
            with_article(&noun)
        );
        // Nothing says what kind of permanent the card becomes.
        let this = std::mem::replace(&mut self.this, ANY_PERMANENT.to_owned());
        let mut gains = Vec::new();
        for modification in play.changed {
            if let Modification::Grant(ix) = *modification {
                gains.push(self.granted(ix));
            }
        }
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
    pub(super) fn x_limit(&mut self, max: &Amount) -> String {
        format!("X can't be greater than {}", self.amount(*max))
    }

    /// "The number of players in the game" ([`Amount::PlayerCount`]).
    pub(super) fn player_count(&mut self, players: Players) -> String {
        if players == Players::EachPlayer {
            "the number of players in the game".to_owned()
        } else {
            format!("the number of {}", self.player(players))
        }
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

    /// "Once each turn, you may cast a creature spell with power 2 or less from the top of your
    /// library" ([`Governed::CastFromLibraryTopOnceEachTurn`]).
    pub(super) fn cast_from_library_top_once_each_turn(
        &mut self,
        players: Players,
        spells: Filter,
    ) -> String {
        let who = self.player(players);
        let whose = self.possessive(players);
        let spell = with_article(&self.noun(spells, Kind::Spell).singular(Kind::Spell));
        format!("once each turn, {who} may cast {spell} from the top of {whose} library")
    }

    /// The lands a permission to play them from another zone names: "lands", "historic lands".
    pub(super) fn played_lands(&mut self, what: Governed) -> String {
        if let Governed::PlayMatchingLandsFrom { lands, .. } = what {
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
}
