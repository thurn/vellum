// Generated from the card store by `just card header`: notes go below the end marker.
//! T'Chaka, Venerable King {G}{W}
//! Legendary Creature — Human Noble Hero, 2/2
//!
//! When T'Chaka enters, mill three cards, then you may put an artifact or land card from among the
//! milled cards into your hand.
//! {3}, Exile this card from your graveyard: You become the monarch. Activate only if you control
//! your commander.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COMMANDER_YOU_CONTROL: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Commander,
            Filter::Owned(&Players::You),
            Filter::Whose(&Players::You),
        ]),
    }),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::TchakaVenerableKing
    .abilities(&[
        when_enters(&sequence(&[
            mill(you(), 3),
            may_choose(
                you(),
                Objects::Matching(
                    &those(),
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::LAND),
                    ]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .only_if(&COMMANDER_YOU_CONTROL)
        .in_graveyard()
        .effect(&become_monarch(you())),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
