//! Discover, as a composition of the vocabulary.

/// "Discover X" ([CR 701.57a]): "“Discover N” means “Exile cards from the top of your library
/// until you exile a nonland card with mana value N or less. You may cast that card without
/// paying its mana cost if the resulting spell’s mana value is less than or equal to N. If you
/// don’t cast it, put that card into your hand. Put the remaining exiled cards on the bottom of
/// your library in a random order.”"
///
/// `$x` is N, a constant [`crate::Amount`]; "N or less" is below N plus one. Monstrous
/// Vortex has it.
///
/// This is a macro because a `const fn` cannot build the `&'static` sequence that holds its
/// argument, as [`crate::backup`] is.
///
/// [CR 701.57a]: https://yawgatog.com/resources/magic-rules/#R70157a
#[macro_export]
macro_rules! discover {
    ($x:expr) => {
        $crate::Effect::Sequence(&[
            $crate::Effect::ExileUntil {
                player: $crate::Players::You,
                matching: $crate::ExileMatch::Card {
                    filter: $crate::Filter::Not(&$crate::Filter::Types($crate::Types::LAND)),
                    below: Some($crate::Amount::Plus(1, &$x)),
                },
                when_found: &$crate::Effect::ForEachObject {
                    objects: $crate::Objects::Those,
                    effect: &$crate::Effect::Sequence(&[
                        $crate::Effect::MayCast {
                            player: $crate::Players::You,
                            card: $crate::Objects::Each,
                            terms: &$crate::CastTerms::FREE,
                            free_below: Some($crate::Amount::Plus(1, &$x)),
                            copy: false,
                            face: $crate::CastFace::Up,
                            within_x: false,
                            any_number: false,
                            instead: None,
                        },
                        $crate::Effect::If {
                            condition: $crate::Condition::Not(&$crate::Condition::Did),
                            then: &$crate::Effect::ReturnToHand($crate::Objects::Each),
                            otherwise: None,
                        },
                    ]),
                },
            },
            $crate::Effect::PutIntoLibrary {
                objects: $crate::Objects::Those,
                position: $crate::LibraryPosition::BottomRandom,
            },
        ])
    };
}
