// Generated from the card store by `just card header`: notes go below the end marker.
//! Nahiri, Heir of the Ancients {2}{R}{W}
//! Legendary Planeswalker — Nahiri, loyalty 4
//!
//! +1: Create a 1/1 white Kor Warrior creature token. You may attach an Equipment you control to
//! it.
//! −2: Look at the top six cards of your library. You may reveal a Warrior or Equipment card from
//! among them and put it into your hand. Put the rest on the bottom of your library in a random
//! order.
//! −3: Nahiri deals damage to target creature or planeswalker equal to twice the number of
//! Equipment you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nahiri, Heir of the Ancients
static KOR_WARRIOR: CardDef = Token::KorWarriorToken.card();

pub static CARD: CardDef = Printed::NahiriHeirOfTheAncients
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            create_tokens(you(), &KOR_WARRIOR, 1),
            for_each_object(
                those(),
                &sequence(&[
                    may_choose(
                        you(),
                        permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Equipment),
                            Filter::Whose(&Players::You),
                        ])),
                        Prompt::new(Purpose::AttachWhich).most(1),
                    ),
                    attach(those(), Objects::Each),
                ]),
            ),
        ])),
        Ability::activated(Cost::loyalty(-2)).effect(&dig(
            you(),
            6,
            Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
                Filter::Subtype(Subtype::Warrior),
                Filter::Subtype(Subtype::Equipment),
            ]))),
            LibraryOrder::Random,
        )),
        Ability::activated(Cost::loyalty(-3))
            .recipient_first()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
            }),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&KOR_WARRIOR]);
