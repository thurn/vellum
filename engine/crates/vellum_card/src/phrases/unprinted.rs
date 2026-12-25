use crate::{Colors, Face, Subtypes, Supertypes, Types};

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
