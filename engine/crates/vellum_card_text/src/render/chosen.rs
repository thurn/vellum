//! The wordings of a chosen value: what a player chooses ("choose a player", "choose a
//! basic land type") and the value an ability reads back ("the chosen player").

use super::Ctx;
use super::abilities::Part;
use super::filters::Kind;
use crate::ability::Ability;
use crate::continuous::Modification;
use crate::continuous::Rewrite;
use crate::{
    ChoiceEffect, ChosenKind, Colors, ControlSpan, Duration, Effect, ExceptIx, Filter,
    LibraryPosition, Objects, Players, Regeneration, Replaced, Supertypes, TriggerEvent, Types,
    Zone,
};
use vellum_card::TurnEffect;

/// The player a permanent chose as it entered, or a resolution chose
/// ([`crate::Players::Chosen`]).
pub(super) const PLAYER: &str = "the chosen player";

/// "Choose a land type and a basic land type. Each land of the first chosen type becomes the second
/// chosen type until end of turn."
pub(super) fn first_type_becomes_second(effects: &[Effect]) -> Option<Vec<String>> {
    let &[
        Effect::ChooseValue {
            player: Players::You,
            kind: ChosenKind::LandType,
            among: None,
        },
        Effect::ChooseValue {
            player: Players::You,
            kind: ChosenKind::BasicLandType,
            among: None,
        },
        Effect::Modify {
            objects:
                Objects::All {
                    zone: Zone::Battlefield,
                    filter:
                        Filter::All(
                            &[
                                Filter::Types(Types::LAND),
                                Filter::Chosen(ChosenKind::LandType),
                            ],
                        ),
                },
            modifications:
                &[
                    Modification::Chosen {
                        kind: ChosenKind::BasicLandType,
                        set: true,
                    },
                ],
            duration: Duration::EndOfTurn,
            ..
        },
    ] = effects
    else {
        return None;
    };
    Some(vec![
        "choose a land type and a basic land type".to_owned(),
        "each land of the first chosen type becomes the second chosen type until end of turn"
            .to_owned(),
    ])
}

/// "As this creature enters, choose a player": `this` chooses a value of `kind` as it enters.
pub(super) fn as_enters(this: &str, kind: ChosenKind) -> String {
    format!("as {this} enters, choose {}", self::kind(kind))
}

/// "As this artifact enters, choose a card type shared among two exiled cards used to craft it"
/// ([`Rewrite::ChooseSharedCardType`]).
pub(super) fn shared_type_as_enters(this: &str, cards: u8) -> String {
    format!(
        "as {this} enters, choose a card type shared among {} exiled cards used to craft it",
        super::words::number(cards)
    )
}

/// "As this land enters, choose a color other than red".
pub(super) fn as_enters_other_than(this: &str, colors: Colors) -> String {
    let not = super::words::color_words(colors);
    format!("{} other than {not}", as_enters(this, ChosenKind::Color))
}

/// "As [this] enters, an opponent chooses a creature type" ([`Rewrite::ChooseByOpponent`]).
pub(super) fn as_enters_of_opponent(this: &str, kind: ChosenKind) -> String {
    format!("as {this} enters, an opponent chooses {}", self::kind(kind))
}

/// "Black or red": the colors a permanent is offered as it enters
/// ([`crate::Replacement::choose_as_enters_among`]).
pub(super) fn one_of_colors(colors: Colors) -> String {
    let words: Vec<String> = (Colors::EACH.into_iter())
        .filter(|&color| colors.intersects(color))
        .map(super::words::color_words)
        .collect();
    super::words::list(&words, "or")
}

/// What [`Modification::ReadColorWordsAsChosen`] says.
pub(super) const COLOR_WORDS: &str = "all instances of color words in the text of spells and \
    permanents are changed to the chosen color word";

/// [`COLOR_WORDS`] as a part of a static ability.
pub(super) fn color_words() -> Part {
    Part::Clause(COLOR_WORDS.to_owned())
}

impl Ctx {
    /// "Each player chooses a creature type and returns any number of cards of that type from
    /// their graveyard to their hand."
    #[expect(
        clippy::unused_self,
        reason = "called as the other readers of a sentence are"
    )]
    pub(super) fn own_types_returned(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Choice(ChoiceEffect::EachChoosesCreatureTypeThenCards),
            Effect::ReturnToHand(Objects::Those),
        ] = effects
        else {
            return None;
        };
        Some(vec![
            "each player chooses a creature type and returns any number of cards of that type \
             from their graveyard to their hand"
                .to_owned(),
        ])
    }

    /// "Put the chosen cards into your hand and the rest on the bottom of your library in a
    /// random order", after each opponent has chosen one of the cards revealed.
    pub(super) fn opponents_chose_of_revealed(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            reveal @ Effect::Reveal(_),
            Effect::Choice(choice @ ChoiceEffect::DistinctByOpponentsAmong { .. }),
            Effect::ReturnToHand(Objects::Those),
            Effect::PutIntoLibrary {
                position: LibraryPosition::BottomRandom,
                ..
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(reveal);
        clauses.push(self.choice(choice));
        clauses.push(
            "put the chosen cards into your hand and the rest on the bottom of your library in \
             a random order"
                .to_owned(),
        );
        Some(clauses)
    }

    /// "The first player controls the second player during the second player's next turn, and
    /// the second player controls the first player during the first player's next turn", of two
    /// targets.
    pub(super) fn each_controls_the_other(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Turn(TurnEffect::ControlPlayerBy {
                controller: Players::Target(first),
                player: Players::Target(second),
                span: ControlSpan::NextTurn,
            }),
            Effect::Turn(TurnEffect::ControlPlayerBy {
                controller: Players::Target(back),
                player: Players::Target(forth),
                span: ControlSpan::NextTurn,
            }),
        ] = *effects
        else {
            return None;
        };
        if first != forth || second != back || first == second {
            return None;
        }
        let one = self.player(Players::Target(first));
        let two = self.player(Players::Target(second));
        Some(vec![
            format!("choose {one} and {two}"),
            "the first player controls the second player during the second player's next turn, \
             and the second player controls the first player during the first player's next turn"
                .to_owned(),
        ])
    }

    /// "Each player chooses a creature type. Each player returns all creature cards of a type
    /// chosen this way from their graveyard to the battlefield."
    pub(super) fn chosen_types_returned(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Choice(choice @ ChoiceEffect::EachPlayerChoosesCreatureType { among }),
            Effect::ReturnToBattlefield(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let card = Kind::Card(None);
        let cards = self.noun(*among, card).plural(card);
        Some(vec![
            self.choice(choice),
            format!(
                "each player returns all {cards} of a type chosen this way from their \
                 graveyard to the battlefield"
            ),
        ])
    }

    /// "Each player chooses a creature type. Destroy all creatures that aren't of a type chosen
    /// this way. They can't be regenerated."
    pub(super) fn unchosen_types_destroyed(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Choice(choice @ ChoiceEffect::EachPlayerChoosesCreatureTypeSparing { among }),
            Effect::Destroy {
                objects: Objects::Those,
                regeneration: Regeneration::Forbidden,
            },
        ] = effects
        else {
            return None;
        };
        let kind = Kind::Permanent;
        let permanents = self.noun(*among, kind).plural(kind);
        Some(vec![
            self.choice(choice),
            format!("destroy all {permanents} that aren't of a type chosen this way"),
            "they can't be regenerated".to_owned(),
        ])
    }

    /// Whether the color the face's object chooses as it enters is a word for its own text change.
    pub(super) fn chooses_color_word(&self) -> bool {
        self.face.is_some_and(|face| {
            (face.abilities.iter())
                .filter_map(Ability::layer)
                .any(|spec| (spec.modifications).contains(&Modification::ReadColorWordsAsChosen))
        })
    }

    /// "A nonland card name", or "a card name other than a basic land card name", which no adjective
    /// says: the name of a card `among` accepts, that a player chooses.
    pub(super) fn card_name_among(&mut self, among: &Filter) -> String {
        if let Filter::Not(Filter::All(
            [
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ]
            | [
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ],
        )) = among
        {
            return "a card name other than a basic land card name".to_owned();
        }
        let kind = Kind::Card(None);
        format!("{} name", self.noun(*among, kind).indefinite(kind))
    }

    /// "Name" or "names": how many card names an ability that reads `named` finds, "the chosen names"
    /// where two players chose one each ([`Rewrite::ChooseNamesWithOpponent`]).
    pub(super) fn chosen_name_or_names(&self, named: crate::Named) -> &'static str {
        let two = named == crate::Named::Chosen
            && self.face.is_some_and(|face| {
                (face.abilities.iter())
                    .filter_map(Ability::replacement)
                    .any(|r| matches!(r.rewrite, Rewrite::ChooseNamesWithOpponent { .. }))
            });
        if two { "names" } else { "name" }
    }

    /// "The chosen creature": the permanent the face's object chose as it entered
    /// ([`Rewrite::ChoosePermanent`]), by the card type it was chosen for.
    pub(super) fn chosen_permanent(&self) -> String {
        let chooses_cards = self.face.is_some_and(|face| {
            (face.abilities.iter()).any(|ability| {
                (ability.replacement()).is_some_and(|r| matches!(r.rewrite, Rewrite::ChooseCard(_)))
            })
        });
        if chooses_cards {
            return "the last chosen card".to_owned();
        }
        let creature = self.face.is_some_and(|face| {
            face.abilities.iter().any(|ability| {
                let Some(&Rewrite::ChoosePermanent { among, .. }) = ability
                    .replacement()
                    .map(|replacement| &replacement.rewrite)
                else {
                    return false;
                };
                let creature = Filter::Types(Types::CREATURE);
                *among == creature
                    || (among.conjunction()).is_some_and(|all| all.contains(&creature))
            })
        });
        let noun = if creature { "creature" } else { "permanent" };
        format!("the chosen {noun}")
    }

    /// Whether the face is of a card type that `among` asks for, so that a permanent it chooses
    /// among them as it enters is "another" one: a creature chooses "another creature" and an Aura
    /// "a creature".
    pub(super) fn is_one_of(&self, among: &Filter) -> bool {
        let differs = |filter: &Filter| {
            matches!(*filter, Filter::Types(types)
                if self.face.is_some_and(|face| !face.types.intersects(types)))
        };
        !differs(among) && !(among.conjunction()).is_some_and(|all| all.iter().any(differs))
    }

    /// "As this creature transforms into [name], choose an opponent", or what the body of a
    /// [`Rewrite::Also`] does: "you get an emblem with ...".
    pub(super) fn as_transforms(
        &mut self,
        this: &str,
        rewrite: Rewrite,
        ability: &Ability,
    ) -> Vec<String> {
        let mut clauses = if let Rewrite::Choose(kind, _) = rewrite {
            vec![format!("choose {}", self::kind(kind))]
        } else if rewrite == Rewrite::AttachToChosenPlayer {
            vec!["attach it to a player".to_owned()]
        } else if let Rewrite::BecomeCopyOf { of, except } = rewrite {
            let mut clauses = vec![self.becomes_copy_of_one(of, except)];
            clauses.extend(self.body(ability.body()));
            clauses
        } else {
            self.body(ability.body())
        };
        let into = self.transforms_into(TriggerEvent::Transforms);
        super::clauses::prefix(&mut clauses, &format!("as {this} {into}, "));
        clauses
    }

    /// "As this Equipment becomes attached to a creature, choose an exiled creature card used to
    /// craft this Equipment" ([`Replaced::ThisAttaches`]).
    pub(super) fn chooses_as_attached(
        &mut self,
        this: &str,
        when: Replaced,
        rewrite: Rewrite,
    ) -> String {
        let to = if let Replaced::ThisAttaches(&to) = when {
            to
        } else {
            Filter::Any
        };
        let to = self.noun(to, Kind::Permanent).indefinite(Kind::Permanent);
        let card = if let Rewrite::ChooseCard(of) = rewrite
            && let Objects::Matching(&Objects::ExiledWithThis, filter) = of
        {
            let kind = Kind::Card(None);
            super::words::with_article(&format!(
                "exiled {}",
                self.noun(filter, kind).singular(kind)
            ))
        } else {
            "an exiled card".to_owned()
        };
        format!("as {this} becomes attached to {to}, choose {card} used to craft {this}")
    }

    /// "It becomes a copy of a creature card exiled with it, except ..." (CR 707.9).
    fn becomes_copy_of_one(&mut self, of: Objects, except: ExceptIx) -> String {
        let what = if let Objects::Matching(&Objects::ExiledWithThis, filter) = of {
            let kind = Kind::Card(None);
            format!(
                "{} exiled with it",
                self.noun(filter, kind).indefinite(kind)
            )
        } else {
            self.objects(of)
        };
        let changes = (self.face.and_then(|face| face.excepts.get(except.index())))
            .map_or(&[][..], |exception| exception.0);
        let excepted = self.copy_changes(changes);
        if excepted.is_empty() {
            format!("it becomes a copy of {what}")
        } else {
            let excepted = excepted.join(" and ");
            format!("it becomes a copy of {what}, except {excepted}")
        }
    }
}

/// "As this enchantment enters, choose Sultai or Abzan": `this` chooses one of `words`
/// ([`ChosenKind::Anchor`]). Or "each player chooses war or peace" ([`ChosenKind::WordOfEach`]).
pub(super) fn of_words(this: &str, kind: ChosenKind, words: &[&str]) -> String {
    let words: Vec<String> = words.iter().map(|&word| word.to_owned()).collect();
    let choose = if kind == ChosenKind::WordOfEach {
        "each player chooses"
    } else {
        "choose"
    };
    format!(
        "as {this} enters, {choose} {}",
        super::words::list(&words, "or")
    )
}

/// What a player chooses a value of `kind` as: "a color", "a card name", "an opponent".
pub(super) fn kind(kind: ChosenKind) -> String {
    match kind {
        ChosenKind::Color => "a color".to_owned(),
        ChosenKind::ColorOrColorless => "colorless or a color".to_owned(),
        ChosenKind::ArtifactOrColor => "artifacts or a color".to_owned(),
        ChosenKind::TwoColors => "two colors".to_owned(),
        ChosenKind::ColorAndCreatureType => "a color and a creature type".to_owned(),
        ChosenKind::CreatureType => "a creature type".to_owned(),
        ChosenKind::PlaneswalkerType => "a planeswalker type".to_owned(),
        ChosenKind::CardName => "a card name".to_owned(),
        ChosenKind::Word => "a color word or a basic land type".to_owned(),
        ChosenKind::Player => "a player".to_owned(),
        ChosenKind::Opponent => "an opponent".to_owned(),
        ChosenKind::TwoPlayers => "two players".to_owned(),
        ChosenKind::BasicLandType => "a basic land type".to_owned(),
        ChosenKind::NonbasicLandType => "a nonbasic land type".to_owned(),
        ChosenKind::LandType => "a land type".to_owned(),
        ChosenKind::SecondBasicLandType => "two basic land types".to_owned(),
        ChosenKind::CardType => "a card type".to_owned(),
        ChosenKind::Parity => "odd or even".to_owned(),
        ChosenKind::Direction => "left or right".to_owned(),
        // The face's own words are listed instead ([`anchors`]).
        ChosenKind::Anchor => "an anchor word".to_owned(),
        ChosenKind::WordOfEach => "a word for each player".to_owned(),
        ChosenKind::Keywords => "abilities".to_owned(),
        // The most a number can be is no limit.
        ChosenKind::A_NUMBER
        | ChosenKind::Number {
            min: 0,
            max: u8::MAX,
        } => "a number".to_owned(),
        ChosenKind::Number { min, max: u8::MAX } => {
            format!("a number greater than {}", min.saturating_sub(1))
        }
        ChosenKind::Number { min, max } => format!("a number between {min} and {max}"),
    }
}

/// What [`crate::Filter::Chosen`] of `kind` says after its noun: "creature spell of the chosen
/// type", "card of the chosen type", "creatures you control of the chosen color", and "all
/// cards with that name", as Cabal Therapy says of the name it chose. Oracle text says "type"
/// for a creature type, a planeswalker type, a basic land type and a card type alike.
pub(super) const fn filter(kind: ChosenKind) -> &'static str {
    match kind {
        ChosenKind::Color | ChosenKind::ColorOrColorless | ChosenKind::ArtifactOrColor => {
            "of the chosen color"
        }
        ChosenKind::TwoColors => "of a chosen color",
        ChosenKind::ColorAndCreatureType => "of the chosen color and type",
        ChosenKind::CreatureType
        | ChosenKind::PlaneswalkerType
        | ChosenKind::BasicLandType
        | ChosenKind::NonbasicLandType
        | ChosenKind::LandType
        | ChosenKind::CardType => "of the chosen type",
        ChosenKind::SecondBasicLandType => "of the second chosen type",
        ChosenKind::CardName => "with that name",
        // `check` refuses a filter of these: a chosen player is `Filter::Whose`.
        ChosenKind::Player | ChosenKind::Opponent | ChosenKind::TwoPlayers => {
            "of the chosen player"
        }
        ChosenKind::Word => "with the chosen word",
        ChosenKind::Parity => "with mana value of the chosen quality",
        ChosenKind::Direction => "in the chosen direction",
        ChosenKind::Anchor | ChosenKind::WordOfEach => "of the chosen word",
        ChosenKind::Number { .. } => "of the chosen number",
        ChosenKind::Keywords => "with the chosen abilities",
    }
}

/// What [`crate::Modification::Chosen`] says after its verb: "is the chosen color in addition
/// to its other colors", "is the chosen color", "is the chosen type in addition to its other
/// types", or "is the chosen type".
pub(super) fn modification(verb: &str, plural: bool, kind: ChosenKind, set: bool) -> String {
    // "Humans you control have each of the chosen abilities."
    if kind == ChosenKind::Keywords {
        let have = if plural { "have" } else { "has" };
        return format!("{have} each of the chosen abilities");
    }
    // "Enchanted creature has landwalk of the chosen type."
    if kind == ChosenKind::LandType {
        let have = if plural { "have" } else { "has" };
        return format!("{have} landwalk of the chosen type");
    }
    let (noun, others) = match kind {
        ChosenKind::Color
        | ChosenKind::ColorOrColorless
        | ChosenKind::ArtifactOrColor
        | ChosenKind::TwoColors => ("color", "colors"),
        ChosenKind::ColorAndCreatureType => ("color and type", "colors and types"),
        ChosenKind::CreatureType
        | ChosenKind::PlaneswalkerType
        | ChosenKind::BasicLandType
        | ChosenKind::NonbasicLandType
        | ChosenKind::LandType
        | ChosenKind::SecondBasicLandType
        | ChosenKind::CardType => ("type", "types"),
        ChosenKind::CardName => ("name", "names"),
        ChosenKind::Word | ChosenKind::Anchor | ChosenKind::WordOfEach => ("word", "words"),
        ChosenKind::Player | ChosenKind::Opponent | ChosenKind::TwoPlayers => ("player", "players"),
        ChosenKind::Parity => ("quality", "qualities"),
        ChosenKind::Direction => ("direction", "directions"),
        ChosenKind::Number { .. } => ("number", "numbers"),
        ChosenKind::Keywords => ("ability", "abilities"),
    };
    // "Basic lands of the first chosen type are the second chosen type."
    let which = if kind == ChosenKind::SecondBasicLandType {
        "second chosen"
    } else {
        "chosen"
    };
    if set {
        format!("{verb} the {which} {noun}")
    } else {
        let its = if plural { "their" } else { "its" };
        format!("{verb} the {which} {noun} in addition to {its} other {others}")
    }
}

/// What [`crate::Modification::Chosen`] says in a resolving effect, after its verb: "becomes the
/// creature type of your choice", or the value of an `earlier` sentence, "becomes that type" and
/// "becomes the chosen color".
pub(super) fn becomes(
    verb: &str,
    plural: bool,
    (kind, set): (ChosenKind, bool),
    earlier: bool,
) -> String {
    let what = match (kind, earlier) {
        (ChosenKind::Color, true) => "the chosen color".to_owned(),
        (_, true) => "that type".to_owned(),
        (_, false) => {
            let kind = self::kind(kind);
            let noun = kind.strip_prefix("a ").unwrap_or(&kind);
            format!("the {noun} of your choice")
        }
    };
    if set {
        return format!("{verb} {what}");
    }
    let its = if plural { "their" } else { "its" };
    let others = if kind == ChosenKind::Color {
        "colors"
    } else {
        "types"
    };
    format!("{verb} {what} in addition to {its} other {others}")
}

/// What [`crate::mana::Kinds::Chosen`] says after its count: "one mana of the chosen color".
pub(super) fn mana(count: &str) -> String {
    format!("{count} mana of the chosen color")
}
