//! Templates for token creation: predefined tokens, tokens with extra adjectives, and tokens
//! whose power and toughness come from an `Amount` ("an X/X ... where X is ...").

use super::super::card::render_ability_of;
use super::super::words::{self, with_article};
use super::super::{Attached, Ctx};
use crate::LayerSpec;
use crate::Modification;
use crate::ability::Ability;
use crate::characteristics::{Keywords, Subtype, Supertypes, Types};
use crate::definition::{CardDef, Face, FaceIx};
use crate::effect::{Amount, Effect, Objects, Players};
use crate::trigger::TriggerEvent;

impl Ctx {
    /// "Two 2/1 white Insect creature tokens with flying", "a Treasure token"
    /// ([CR 111.10](https://yawgatog.com/resources/magic-rules/#R11110)): a predefined token
    /// is named by its subtype alone.
    pub(in crate::render) fn tokens(&mut self, token: &'static CardDef, count: Amount) -> String {
        self.tokens_with_adjectives(token, count, "")
    }

    pub(in crate::render) fn tokens_with_adjectives(
        &mut self,
        token: &'static CardDef,
        count: Amount,
        adjectives: &str,
    ) -> String {
        self.sized_tokens(token, count, adjectives, None)
    }

    /// "Create an X/X blue Shark creature token with flying", with ", where X is [size]" when
    /// the size is another amount ([`crate::Effect::CreateSizedTokens`]).
    pub(in crate::render) fn create_sized_tokens(&mut self, sized: &crate::SizedTokens) -> String {
        self.sized_tokens_arriving(sized, crate::effect::Arrival::NONE)
    }

    /// "Then for each opponent with three or more poison counters, you create another one of those
    /// tokens", after an instruction that created one of them of the same size.
    pub(in crate::render) fn another_token_for_each(
        &mut self,
        previous: Option<&Effect>,
        effect: &Effect,
    ) -> Option<String> {
        let (Some(Effect::CreateSizedTokens(first)), Effect::CreateSizedTokens(more)) =
            (previous, effect)
        else {
            return None;
        };
        let Amount::PlayersWho(players, condition) = more.count else {
            return None;
        };
        if first.count != Amount::Fixed(1)
            || (first.player, more.player) != (Players::You, Players::You)
            || !std::ptr::eq(first.token, more.token)
            || first.size != more.size
        {
            return None;
        }
        let one = self.players_who(players, *condition).0;
        let one = one.replacen(" who has ", " with ", 1);
        Some(format!(
            "then for each {one}, you create another one of those tokens"
        ))
    }

    /// [`Ctx::create_sized_tokens`], of tokens that arrive as `arrival` says: "create a tapped
    /// and attacking X/X green Dinosaur creature token with trample".
    pub(in crate::render) fn sized_tokens_arriving(
        &mut self,
        sized: &crate::SizedTokens,
        arrival: crate::effect::Arrival,
    ) -> String {
        let adjectives = match (arrival.tapped, arrival.attacking.is_some()) {
            (true, true) => "tapped and attacking ",
            (true, false) => "tapped ",
            _ => "",
        };
        let size_said = x_size(sized.token);
        // Only one card's owner can be meant: "the exiled card's owner creates ...".
        if sized.player == Players::OwnerOf(crate::Objects::ExiledWithThis) {
            let tokens = self.sized_tokens(sized.token, sized.count, "", Some(&size_said));
            let tokens = match tokens.strip_prefix("a X/") {
                Some(rest) => format!("an X/{rest}"),
                None => tokens,
            };
            let size = if sized.size == Amount::ManaValue(crate::Objects::ExiledWithThis) {
                "the mana value of the exiled card".to_owned()
            } else {
                self.amount(sized.size)
            };
            return format!("the exiled card's owner creates {tokens}, where X is {size}");
        }
        self.clause(sized.player, ("create", "creates"), |c| {
            let tokens = c.sized_tokens(sized.token, sized.count, adjectives, Some(&size_said));
            // "X" is said "ex": "an X/X".
            let tokens = match tokens.strip_prefix("a X/") {
                Some(rest) => format!("an X/{rest}"),
                None => tokens,
            };
            if sized.size == Amount::Carried
                && (c.trigger)
                    .is_some_and(|trigger| trigger.event == TriggerEvent::DiesTotalingPower)
            {
                // The Skullspore Nexus's own wording, with no X.
                format!(
                    "{} with base power and toughness each equal to the total power of those \
                     creatures",
                    tokens.replacen("an X/X ", "a ", 1)
                )
            } else if sized.size == Amount::X {
                tokens
            } else if sized.size == Amount::ManaValue(crate::Objects::TriggeredOn) {
                // After the token, "its" would be the token's: "that spell's mana value".
                format!("{tokens}, where X is {}'s mana value", c.triggered_on())
            } else {
                format!("{tokens}, where X is {}", c.amount(sized.size))
            }
        })
    }

    /// "Create an X/X creature token of the chosen color and type, where X is the number of charge
    /// counters on this artifact" ([`crate::Bring::SizedTokensOfChosen`]). The token's own color
    /// and type are not said, since the source's choice gives it both.
    pub(in crate::render) fn sized_tokens_of_chosen(
        &mut self,
        sized: &crate::SizedTokens,
    ) -> String {
        self.clause(sized.player, ("create", "creates"), |c| {
            let tokens = if sized.count == Amount::Fixed(1) {
                "an X/X creature token".to_owned()
            } else {
                c.count_of(sized.count, "X/X creature token", "X/X creature tokens")
            };
            let size = c.amount(sized.size);
            format!("{tokens} of the chosen color and type, where X is {size}")
        })
    }

    /// "Create a black Zombie creature token with power equal to that card's power and toughness
    /// equal to that card's toughness" ([`crate::Bring::TokenWithStats`]).
    pub(in crate::render) fn token_with_stats(
        &mut self,
        token: &'static CardDef,
        from: crate::Objects,
    ) -> String {
        // The token's printed size is not the one it gets, so none is said.
        let token = self.sized_tokens(token, Amount::Fixed(1), "", Some("_"));
        let token = token.replacen("_ ", "", 1);
        let card = self.objects(from);
        // After the token, "it" would be the token.
        let card = if card == "it" { "that card" } else { &card };
        format!(
            "create {token} with power equal to {card}'s power and toughness equal to \
             {card}'s toughness"
        )
    }

    /// "Create a colorless Construct artifact creature token named Twin that's attacking. Its
    /// power is equal to this creature's power and its toughness is equal to this creature's
    /// toughness" ([`crate::Bring::TokenWithSizeArriving`]).
    pub(in crate::render) fn token_with_size(
        &mut self,
        token: &'static CardDef,
        (power, toughness): (&'static Amount, &'static Amount),
        arrival: crate::effect::Arrival,
    ) -> String {
        // The token's printed size is not the one it gets, so none is said.
        let token = self.sized_tokens(token, Amount::Fixed(1), "", Some("_"));
        let token = token.replacen("_ ", "", 1);
        let attacking = if arrival.attacking.is_some() {
            " that's attacking"
        } else {
            ""
        };
        let power = self.amount(*power);
        let toughness = self.amount(*toughness);
        format!(
            "create {token}{attacking}. its power is equal to {power} and its toughness is \
             equal to {toughness}"
        )
    }

    /// "A Spellgorger Weird token". CR 111.3: "The spell or ability that creates a token may
    /// define the values of any number of characteristics for the token." A card that says
    /// only its name leaves them to the token the set prints.
    fn named_only_tokens(&mut self, name: &str, count: Amount, adjectives: &str) -> String {
        let one = format!("{adjectives}{name} token");
        if count == Amount::Fixed(1) {
            return with_article(&one);
        }
        self.count_of(count, &one, &format!("{adjectives}{name} tokens"))
    }

    /// "Create a 0/0 colorless Thopter artifact creature token with flying, then put a +1/+1
    /// counter on it for each card put into your graveyard this way"
    /// ([`crate::Effect::CreateTokensWithCounters`]).
    pub(in crate::render) fn create_countered_tokens(
        &mut self,
        made: &crate::CounteredTokens,
    ) -> String {
        let created = self.create_tokens(
            made.player,
            made.token,
            made.count,
            crate::effect::Arrival::NONE,
        );
        let on = if made.count == Amount::Fixed(1) {
            "it"
        } else {
            "each of them"
        };
        let put = if made.player == Players::You {
            "put"
        } else {
            "puts"
        };
        let kind = made.kind.name();
        if made.counters == Amount::ThatMany {
            let whose = self.possessive(made.player);
            return format!(
                "{created}, then {put} {} counter on {on} for each card put into {whose} \
                 graveyard this way",
                with_article(kind)
            );
        }
        let counters = self.count_of(
            made.counters,
            &format!("{kind} counter"),
            &format!("{kind} counters"),
        );
        // "... and puts a number of +1/+1 counters on it equal to the total power of ...".
        if let Some((number, amount)) = counters.split_once(" equal to ") {
            return format!("{created} and {put} {number} on {on} equal to {amount}");
        }
        format!("{created}, then {put} {counters} on {on}")
    }

    /// [`Ctx::tokens_with_adjectives`], with the power and toughness `size` says in place of
    /// the face's when it has one.
    fn sized_tokens(
        &mut self,
        token: &'static CardDef,
        count: Amount,
        adjectives: &str,
        size: Option<&str>,
    ) -> String {
        let Some(face) = token.faces.first() else {
            return self.count_of(count, "token", "tokens");
        };
        if face.named_only {
            return self.named_only_tokens(token.name, count, adjectives);
        }
        let subtypes = &self.token_subtypes(token, face);
        // A token whose ability sets its size may have no printed power and toughness.
        let printed = face.power.zip(face.toughness);
        let sized = printed.is_some() || face.abilities.iter().any(sets_own_size);
        let (one, many) = if sized {
            let (power, toughness) = printed.unwrap_or_default();
            let all_colors = face.defined_colors() == crate::Colors::ALL;
            let colors = said_first(face.defined_colors());
            let types = words::type_line(face.types.minus(Types::KINDRED));
            // CR 111.3: "The spell or ability that creates a token may define the values of
            // any number of characteristics for the token."
            let mut keywords = words::keywords(face.keywords);
            // Token creation text puts trample before haste, whatever else the token has.
            let trample = keywords.iter().position(|word| word == "trample");
            let haste = keywords.iter().position(|word| word == "haste");
            if let (Some(trample), Some(haste)) = (trample, haste)
                && haste < trample
            {
                keywords.swap(trample, haste);
            }
            // An ability of a token is the token's own, so its quoted text names the
            // token ("Sacrifice this token: Add {C}."), not the spell that creates it.
            // A token that sets its own size has no size in the sentence, and a named one
            // calls itself by its name: "Beau's power and toughness are each equal to ...".
            let (own_size, this) = token_self_reference(token, face, subtypes, size);
            let spell_this = std::mem::replace(&mut self.this, this);
            // The size is said as its power and toughness ("an X/X"), not quoted.
            keywords.extend(self.token_abilities(token, face));
            self.this = spell_this;
            let with = if keywords.is_empty() {
                String::new()
            } else {
                format!(" with {}", words::list(&keywords, "and"))
            };
            let mut supertypes = words::supertypes(face.supertypes).join(" ");
            if !supertypes.is_empty() {
                supertypes.push(' ');
            }
            let size = size.map_or_else(|| format!("{power}/{toughness}"), str::to_owned);
            let spaced = if own_size {
                String::new()
            } else {
                format!("{size} ")
            };
            let named = format!("{adjectives}{supertypes}{spaced}{colors}{subtypes} {types}");
            let (is_all, are_all) = said_last(all_colors);
            // A token the effect names, as "create Marit Lage, a legendary 20/20 black Avatar
            // creature token" does. One the effect doesn't name is named by its subtypes and
            // the word "Token" (CR 111.4), which the text doesn't say.
            if token.name != format!("{subtypes} Token") && count == Amount::Fixed(1) {
                if supertypes.is_empty() && all_colors {
                    let token_of = format!("{adjectives}{size} {subtypes} {types} token");
                    return all_colors_named(&token_of, token.name, &keywords);
                }
                // Only a legendary token is named first: "create a 2/1 ... token with flying
                // named Ballistic Boulder".
                if !face.supertypes.contains(Supertypes::LEGENDARY) {
                    let one = format!("{named} token{is_all}{with} named {}", token.name);
                    return with_article(&one);
                }
                return format!(
                    "{}, {}",
                    token.name,
                    with_article(&format!("{named} token{is_all}{with}"))
                );
            }
            // A token with a name of its own keeps it however many are made: "create two
            // ... creature tokens named Cadet".
            let name = if token.name.ends_with(" Token") {
                String::new()
            } else {
                format!(" named {}", token.name)
            };
            // The name comes before a quoted ability: "tokens named Blue Horror with "..."".
            let (before, after) = if with.contains('"') {
                (name.as_str(), "")
            } else {
                ("", name.as_str())
            };
            (
                format!("{named} token{is_all}{before}{with}{after}"),
                format!("{named} tokens{are_all}{before}{with}{after}"),
            )
        } else if subtypes.is_empty()
            // A token named by the effect, not by its subtypes (CR 111.4). A Role is made by
            // its own instruction, which says its name.
            || !token.name.ends_with(" Token")
                && !face.subtypes.read(&self.words).contains(Subtype::Role)
        {
            let (one, many) = self.named_tokens(token, face, subtypes, adjectives);
            // "Create [name], a legendary colorless Equipment artifact token with ...".
            if face.supertypes.contains(Supertypes::LEGENDARY) && count == Amount::Fixed(1) {
                let unnamed = one.replacen(&format!(" named {}", token.name), "", 1);
                return format!("{}, {}", token.name, with_article(&unnamed));
            }
            (one, many)
        } else {
            (
                format!("{adjectives}{subtypes} token"),
                format!("{adjectives}{subtypes} tokens"),
            )
        };
        if let Some(said) = self.tokens_for_each(count, &one) {
            return said;
        }
        self.count_of(count, &one, &many)
    }

    /// One token "for each" of what `count` counts, where Oracle text words the number so.
    fn tokens_for_each(&mut self, count: Amount, one: &str) -> Option<String> {
        if self.where_x || self.says_number_of() {
            return None;
        }
        let each = match count {
            // Mycoloth's "create a 1/1 green Saproling creature token for each +1/+1 counter on
            // this creature".
            Amount::Counters(objects, kind) => {
                format!("{} counter on {}", kind.name(), self.objects(objects))
            }
            // Domain's "Create a 1/1 blue Bird creature token with flying for each basic land
            // type among lands you control."
            Amount::Distinct(crate::Quality::BasicLandType, objects) => {
                format!("basic land type among {}", self.tallied(*objects))
            }
            _ => return None,
        };
        Some(format!("{} for each {each}", words::with_article(one)))
    }

    /// The subtypes of a token, as the text that creates it says them.
    fn token_subtypes(&mut self, token: &CardDef, face: &Face) -> String {
        // CR 612.4: "A token’s subtypes and rules text are defined by the spell or ability
        // that created the token."
        let subtypes: Vec<&str> = face
            .subtypes
            .read(&self.words)
            .iter()
            .map(crate::Subtype::name)
            .collect();
        let subtypes = subtypes.join(" ");
        // Changeling supplies every creature type to the face. For a token named from its
        // type line (CR 111.4), its name preserves the subtypes the creating effect actually says.
        // A token named for exactly its subtypes keeps the order its name gives them, which
        // is the order of its type line ("Scorpion Dragon"), not the order Vellum stores them.
        let in_name_order = |printed: &str| {
            let mut named: Vec<&str> = printed.split(' ').collect();
            let mut stored: Vec<&str> = subtypes.split(' ').collect();
            named.sort_unstable();
            stored.sort_unstable();
            named == stored
        };
        if let Some(printed) = token.name.strip_suffix(" Token")
            && (face.keywords.contains(Keywords::CHANGELING) || in_name_order(printed))
        {
            printed.to_owned()
        } else {
            subtypes
        }
    }

    /// A token without power and toughness that the effect names: "a colorless artifact token
    /// named [name] with "..."", with its subtypes before its card types. The singular and the
    /// plural, without an article or a count.
    fn named_tokens(
        &mut self,
        token: &'static CardDef,
        face: &Face,
        subtypes: &str,
        adjectives: &str,
    ) -> (String, String) {
        let colors = words::colors_in_pair_order(face.defined_colors());
        // A land token is said with no color: "a tapped Planet land token named New Planet".
        let colors = if !colors.is_empty() {
            format!("{} ", words::list(&colors, "and"))
        } else if face.types == Types::LAND {
            String::new()
        } else {
            "colorless ".to_owned()
        };
        let mut types = words::type_line(face.types.minus(Types::KINDRED));
        if !subtypes.is_empty() {
            types = format!("{subtypes} {types}");
        }
        let spell_this = std::mem::replace(&mut self.this, "this token".to_owned());
        // "Equipped creature" in a quoted ability is the token's, not the creating card's.
        let attached = self.attached;
        if face.subtypes.read(&self.words).contains(Subtype::Equipment) {
            self.attached = Attached::Equipment;
        }
        let mut abilities = words::keywords(face.keywords);
        // "A land token named Everywhere that is every basic land type": its types, which
        // the token's definition gives it by an ability (CR 305.7).
        let every_type = abilities.is_empty()
            && matches!(face.abilities, [only] if matches!(
                only.layer(),
                Some(LayerSpec {
                    affected: Objects::This,
                    condition: None,
                    modifications: [Modification::AddEveryBasicLandType],
                })
            ));
        if !every_type {
            abilities.extend(self.token_abilities(token, face));
        }
        (self.this, self.attached) = (spell_this, attached);
        // A quotation that the list goes on after has no period.
        if let Some((_, before)) = abilities.split_last_mut() {
            for quoted in before {
                if let Some(open) = quoted.strip_suffix(".\"") {
                    *quoted = format!("{open}\"");
                } else if let Some(open) = quoted.strip_suffix(".'\"") {
                    *quoted = format!("{open}'\"");
                }
            }
        }
        let with = if every_type {
            " that is every basic land type".to_owned()
        } else if abilities.is_empty() {
            String::new()
        } else {
            format!(" with {}", words::list(&abilities, "and"))
        };
        let name = token.name.strip_suffix(" Token").unwrap_or(token.name);
        let mut supertypes = words::supertypes(face.supertypes).join(" ");
        if !supertypes.is_empty() {
            supertypes.push(' ');
        }
        let named = format!("{adjectives}{supertypes}{colors}{types}");
        (
            format!("{named} token named {name}{with}"),
            format!("{named} tokens named {name}{with}"),
        )
    }

    /// Each ability of a token as the text creating it quotes it. Two rules that Oracle says
    /// as one sentence ([`Ctx::combat_only_with`]) are one quotation.
    fn token_abilities(&mut self, token: &'static CardDef, face: &Face) -> Vec<String> {
        let mut said = Vec::new();
        let mut previous: Option<&Ability> = None;
        for ability in face.abilities {
            if ability.is_sized_by_x()
                || crate::render::block_keywords::said_by_keywords(face, ability)
            {
                continue;
            }
            let both = previous
                .filter(|_| ability.shares_paragraph())
                .and_then(|before| self.combat_only_with(before, ability));
            if let Some(both) = both {
                said.pop();
                said.push(format!("\"{both}\""));
            } else if grants_an_ability(ability) {
                // The ability it gives is one of the token's own, quoted inside the quotation:
                // "Equipped creature has '{1}, {T}, Sacrifice Rock: ...'".
                let text = render_ability_of(token, FaceIx::FRONT, ability);
                said.push(format!("\"{}\"", text.replace('"', "'")));
            } else {
                self.recorded = face.wording_of(ability);
                said.push(self.quoted(ability));
                self.recorded = None;
            }
            previous = Some(ability);
        }
        said
    }
}

/// Whether a static ability gives an object an ability of its card.
fn grants_an_ability(ability: &Ability) -> bool {
    ability.layer().is_some_and(|layer| {
        (layer.modifications.iter()).any(|part| matches!(part, Modification::Grant(_)))
    })
}

/// Whether an ability of the token sets its size, so that the sentence leaves it out, and what
/// the token calls itself. `size` is what the effect gives it, which is still said: "an X/X".
fn token_self_reference(
    token: &CardDef,
    face: &Face,
    subtypes: &str,
    size: Option<&str>,
) -> (bool, String) {
    let own_size = size.is_none() && face.abilities.iter().any(sets_own_size);
    let this = if own_size && token.name != format!("{subtypes} Token") {
        token.name.to_owned()
    } else {
        "this token".to_owned()
    };
    (own_size, this)
}

/// Whether `ability` defines both the power and the toughness of its own object.
fn sets_own_size(ability: &Ability) -> bool {
    ability.layer().is_some_and(|layer| {
        layer.affected == Objects::This
            && layer.modifications.iter().any(|modification| {
                matches!(
                    modification,
                    Modification::DefinePt {
                        power: Some(_),
                        toughness: Some(_),
                    }
                )
            })
    })
}

/// "A 4/4 Dragon creature token named Reliquary Dragon that's all colors. It has flying, ...".
fn all_colors_named(token: &str, name: &str, keywords: &[String]) -> String {
    let has = if keywords.is_empty() {
        String::new()
    } else {
        format!(". It has {}", words::list(keywords, "and"))
    };
    format!(
        "{} named {name} that's all colors{has}",
        with_article(token)
    )
}

/// The colors that a token's text says before its subtypes, with a space after them. "A 2/2
/// Elemental creature token that's all colors" says its five colors last ([`said_last`]).
fn said_first(colors: crate::Colors) -> String {
    let named = words::colors_in_pair_order(colors);
    if named.is_empty() {
        "colorless ".to_owned()
    } else if colors == crate::Colors::ALL {
        String::new()
    } else {
        format!("{} ", words::list(&named, "and"))
    }
}

/// What the text of one token and of several says after "token" when they have all five colors.
fn said_last(all_colors: bool) -> (&'static str, &'static str) {
    if all_colors {
        (" that's all colors", " that are all colors")
    } else {
        ("", "")
    }
}

/// How the size of a token created with an X is said: "X/X", or "X/1" where only its power is
/// that X.
fn x_size(token: &CardDef) -> String {
    let power_only = token.faces.first().and_then(|face| {
        let sized = face.abilities.iter().find(|a| a.is_sized_by_x())?;
        let [
            Modification::DefinePt {
                toughness: None, ..
            },
        ] = sized.layer()?.modifications
        else {
            return None;
        };
        face.toughness
    });
    power_only.map_or_else(|| "X/X".to_owned(), |toughness| format!("X/{toughness}"))
}
