// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Alara {W}{U}{B}{R}{G}
//! Battle — Siege, defense 7
//!
//! When this Siege enters, exile cards from the top of your library until you exile two nonland
//! cards with mana value 4 or less. You may cast one of those two cards without paying its mana
//! cost. Put one of them into your hand. Then put the other cards exiled this way on the bottom of
//! your library in a random order.
//!
//! Awaken the Maelstrom
//! Sorcery
//!
//! Awaken the Maelstrom is all colors.
//! Target player draws two cards. You may put an artifact card from your hand onto the battlefield.
//! Create a token that's a copy of a permanent you control. Distribute three +1/+1 counters among
//! one, two, or three creatures you control. Destroy target permanent an opponent controls.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAST_ONE: Effect = may_cast_free(Players::You, Objects::Those);

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfAlara,
    PrintedShape::InvasionOfAlara,
    &[
        Printed::InvasionOfAlara.abilities(&[
            Ability::siege(),
            when_enters(&Effect::Bring(Bring::ExileUntilCastOne {
                player: Players::You,
                filter: Filter::All(&[nonland(), mana_value_at_most(4)]),
                matches: 2,
                cast: &CAST_ONE,
            })),
        ]),
        Printed::AwakenTheMaelstrom.abilities(&[Ability::spell()
            .targeting(&[
                TargetSpec::player(),
                TargetSpec::permanent(Filter::Whose(&Players::EachOpponent)),
            ])
            .effect(&sequence(&[
                draw(target_player(), 2),
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::ARTIFACT)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&PUT),
                choose(
                    you(),
                    permanents(yours()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                create_copy(you(), those()),
                const {
                    choosing_some(distribute_among(
                        permanents(creature_you_control()),
                        CounterKind::PlusOne,
                        3,
                    ))
                },
                destroy(nth_target(1)),
            ]))]),
    ],
);

static PUT: PutOnto = onto_battlefield(those());

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
