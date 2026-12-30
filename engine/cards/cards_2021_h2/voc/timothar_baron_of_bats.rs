// Generated from the card store by `just card header`: notes go below the end marker.
//! Timothar, Baron of Bats {4}{B}{B}
//! Legendary Creature — Vampire Noble, 4/4
//!
//! Ward—Discard a card.
//! Whenever another nontoken Vampire you control dies, you may pay {1} and exile it. If you do,
//! create a 1/1 black Bat creature token with flying. It gains "When this token deals combat damage
//! to a player, sacrifice it and return the exiled card to the battlefield tapped."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static BAT: CardDef = Token::BatToken.keywords(Keywords::FLYING).card();

/// The Vampire's card, while it is where dying put it.
const IT: Objects = Objects::TriggeredOnIn(Zone::Graveyard);

/// Nothing is asked once the card has left the graveyard: a cost that can't be paid in full can't
/// be paid at all ([CR 118.3]): "A player can't pay a cost without having the necessary resources
/// to pay it fully."
///
/// Each Bat is linked to the one card exiled as it was created ([CR 607.5]): "If an object acquires
/// a pair of linked abilities as part of the same effect, the abilities will be similarly linked to
/// one another on that object".
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
/// [CR 607.5]: https://yawgatog.com/resources/magic-rules/#R6075
pub static CARD: CardDef = Printed::TimotharBaronOfBats
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::discard(Filter::Any)])),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::Another(Filter::All(&[
                Filter::Subtype(Subtype::Vampire),
                yours(),
                nontoken(),
            ])),
        ))
        .effect(&if_then(
            Condition::Is(IT, Filter::Any),
            &sequence(&[
                may_pay(you(), mana("{1}")),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        exile(IT),
                        if_then(
                            if_you_do(),
                            &sequence(&[
                                create_tokens(you(), &BAT, 1),
                                Effect::Keyword(&KeywordEffect::LinkExiled {
                                    cards: Objects::ExiledThisWay,
                                    to: those(),
                                }),
                                modify(those(), &[Modification::grant(0)], Duration::Indefinite),
                            ]),
                        ),
                    ]),
                ),
            ]),
        )),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            sacrifice(this()),
            put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield_under(exiled_with_this(), you())
            }),
        ])),
    ])
    .card()
    .creating(&[&BAT]);
