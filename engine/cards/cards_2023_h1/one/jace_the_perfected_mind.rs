// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace, the Perfected Mind {2}{U}{U/P}
//! Legendary Planeswalker — Jace, loyalty 5
//!
//! Compleated ({U/P} can be paid with {U} or 2 life. If life was paid, this planeswalker enters
//! with two fewer loyalty counters.)
//! +1: Until your next turn, up to one target creature gets -3/-0.
//! −2: Target player mills three cards. Then if a graveyard has twenty or more cards in it, you
//! draw three cards. Otherwise, you draw a card.
//! −X: Target player mills three times X cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JaceThePerfectedMind
    .abilities(&[
        Ability::compleated(),
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-3, 0)],
                Duration::UntilYourNextTurn,
            )),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                mill(target_player(), 3),
                if_else(
                    Condition::Compare(
                        Amount::Most(
                            Players::EachPlayer,
                            &Amount::Count(&graveyard_of(&Players::You)),
                        ),
                        Comparison::AtLeast,
                        Amount::Fixed(20),
                    ),
                    &draw(you(), 3),
                    &draw(you(), 1),
                ),
            ])),
        Ability::activated(Cost::loyalty_x())
            .target(&TargetSpec::player())
            .effect(&Effect::Mill {
                player: target_player(),
                count: Amount::Times(3, &Amount::X),
            }),
    ])
    .wordings(&[Wording::of(2)
        .says_you()
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::It)])])
    .card();
