//! Templates for token creation: predefined tokens, tokens with extra adjectives, and tokens
//! whose power and toughness come from an `Amount` ("an X/X ... where X is ...").

use super::super::Ctx;
use super::super::words::{self, with_article};
use crate::ability::Ability;
use crate::characteristics::{Keywords, Types};
use crate::definition::{CardDef, Face};
use crate::effect::Amount;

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
        self.clause(sized.player, ("create", "creates"), |c| {
            let tokens = c.sized_tokens(sized.token, sized.count, "", Some("X/X"));
            // "X" is said "ex": "an X/X".
            let tokens = match tokens.strip_prefix("a X/X") {
                Some(rest) => format!("an X/X{rest}"),
                None => tokens,
            };
            if sized.size == Amount::X {
                tokens
            } else if sized.size == Amount::ManaValue(crate::Objects::TriggeredOn) {
                // After the token, "its" would be the token's: "that spell's mana value".
                format!("{tokens}, where X is {}'s mana value", c.triggered_on())
            } else {
                format!("{tokens}, where X is {}", c.amount(sized.size))
            }
        })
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
        let subtypes = if let Some(printed) = token.name.strip_suffix(" Token")
            && (face.keywords.contains(Keywords::CHANGELING) || in_name_order(printed))
        {
            printed
        } else {
            &subtypes
        };
        let (one, many) = if let (Some(power), Some(toughness)) = (face.power, face.toughness) {
            let colors = words::colors_in_pair_order(face.defined_colors());
            let colors = if colors.is_empty() {
                "colorless".to_owned()
            } else {
                words::list(&colors, "and")
            };
            let types = words::types(face.types.minus(Types::KINDRED)).join(" ");
            // CR 111.3: "The spell or ability that creates a token may define the values of
            // any number of characteristics for the token."
            let mut keywords = words::keywords(face.keywords);
            if face
                .keywords
                .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
            {
                // Token creation text puts trample before haste when it grants both.
                let trample = keywords.iter().position(|word| word == "trample");
                let haste = keywords.iter().position(|word| word == "haste");
                if let (Some(trample), Some(haste)) = (trample, haste) {
                    keywords.swap(trample, haste);
                }
            }
            // An ability of a token is the token's own, so its quoted text names the
            // token ("Sacrifice this token: Add {C}."), not the spell that creates it.
            let spell_this = std::mem::replace(&mut self.this, "this token".to_owned());
            // The size is said as its power and toughness ("an X/X"), not quoted.
            keywords.extend(self.token_abilities(face));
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
            let named = format!("{adjectives}{supertypes}{size} {colors} {subtypes} {types}");
            // A token the effect names, as "create Marit Lage, a legendary 20/20 black Avatar
            // creature token" does. One the effect doesn't name is named by its subtypes and
            // the word "Token" (CR 111.4), which the text doesn't say.
            if token.name != format!("{subtypes} Token") && count == Amount::Fixed(1) {
                return format!(
                    "{}, {}",
                    token.name,
                    with_article(&format!("{named} token{with}"))
                );
            }
            (
                format!("{named} token{with}"),
                format!("{named} tokens{with}"),
            )
        } else if subtypes.is_empty() {
            self.named_tokens(token, face, adjectives)
        } else {
            (
                format!("{adjectives}{subtypes} token"),
                format!("{adjectives}{subtypes} tokens"),
            )
        };
        // Mycoloth's "create a 1/1 green Saproling creature token for each +1/+1 counter on this
        // creature".
        if let Amount::Counters(objects, kind) = count {
            return format!(
                "{} for each {} counter on {}",
                words::with_article(&one),
                kind.name(),
                self.objects(objects)
            );
        }
        self.count_of(count, &one, &many)
    }
    /// A token with no subtype is named by the effect: "a colorless artifact token named
    /// Munitions with "..."". The singular and the plural, without an article or a count.
    fn named_tokens(&mut self, token: &CardDef, face: &Face, adjectives: &str) -> (String, String) {
        let colors = words::colors_in_pair_order(face.defined_colors());
        let colors = if colors.is_empty() {
            "colorless".to_owned()
        } else {
            words::list(&colors, "and")
        };
        let types = words::types(face.types.minus(Types::KINDRED)).join(" ");
        let spell_this = std::mem::replace(&mut self.this, "this token".to_owned());
        let mut abilities = words::keywords(face.keywords);
        abilities.extend(self.token_abilities(face));
        self.this = spell_this;
        let with = if abilities.is_empty() {
            String::new()
        } else {
            format!(" with {}", words::list(&abilities, "and"))
        };
        let name = token.name.strip_suffix(" Token").unwrap_or(token.name);
        let mut supertypes = words::supertypes(face.supertypes).join(" ");
        if !supertypes.is_empty() {
            supertypes.push(' ');
        }
        let named = format!("{adjectives}{supertypes}{colors} {types}");
        (
            format!("{named} token named {name}{with}"),
            format!("{named} tokens named {name}{with}"),
        )
    }

    /// Each ability of a token as the text creating it quotes it. Two rules that Oracle says
    /// as one sentence ([`Ctx::combat_only_with`]) are one quotation.
    fn token_abilities(&mut self, face: &Face) -> Vec<String> {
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
            } else {
                said.push(self.quoted(ability));
            }
            previous = Some(ability);
        }
        said
    }
}
