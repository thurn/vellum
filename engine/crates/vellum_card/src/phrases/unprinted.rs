use crate::{Colors, Face, ManaCost, Subtypes, Supertypes, Types};

/// A token that the card store has no printing of, or only one whose name or colors are not
/// the ones its maker's text says today ("create a 1/1 white Tribble creature token"), with
/// the characteristics that the creating effect defines ([CR 111.3]): "The spell or ability
/// that creates a token may define the values of any number of characteristics for the
/// token. This becomes the token's “text.” The characteristic values defined this way are
/// the token's copiable values." `name` is its subtypes and "Token" unless the effect names
/// it ([CR 111.4]), and `stats` its power and toughness, if it has them. The card file adds
/// keywords and abilities, then calls `.card()`. A token that a printing shows starts from
/// its `Token::` constant instead.
///
/// [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
/// [CR 111.4]: https://yawgatog.com/resources/magic-rules/#R1114
pub const fn unprinted_token(
    name: &'static str,
    supertypes: Supertypes,
    types: Types,
    subtypes: Subtypes,
    colors: Colors,
    stats: Option<(i8, i8)>,
) -> Face {
    let face = Face::EMPTY
        .unprinted()
        .named(name)
        .supertypes(supertypes)
        .types(types)
        .subtypes(subtypes)
        .colors(colors);
    match stats {
        Some((power, toughness)) => face.power_toughness(power, toughness),
        None => face,
    }
}

/// An [`unprinted_token`] whose creating effect also defines its mana cost ("It's a {6}
/// artifact with …"), which is one of its copiable values ([CR 111.3]) and what its mana
/// value comes from ([CR 202.3]): "The mana value of an object is a number equal to the total
/// amount of mana in its mana cost, regardless of color." A card file can't call
/// [`Face::cost`], which would type a printed card's cost by hand.
///
/// [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
/// [CR 202.3]: https://yawgatog.com/resources/magic-rules/#R2023
pub const fn unprinted_token_with_cost(
    name: &'static str,
    cost: ManaCost,
    supertypes: Supertypes,
    types: Types,
    subtypes: Subtypes,
    colors: Colors,
    stats: Option<(i8, i8)>,
) -> Face {
    unprinted_token(name, supertypes, types, subtypes, colors, stats).cost(cost)
}
