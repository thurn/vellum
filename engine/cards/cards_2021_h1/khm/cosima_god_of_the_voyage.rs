// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosima, God of the Voyage {2}{U}
//! Legendary Creature — God, 2/4
//!
//! At the beginning of your upkeep, you may exile Cosima. If you do, it gains "Whenever a land you
//! control enters, if Cosima is exiled, you may put a voyage counter on it. If you don't, return
//! Cosima to the battlefield with X +1/+1 counters on it and draw X cards, where X is the number of
//! voyage counters on it."
//!
//! The Omenkeel {1}{U}
//! Legendary Artifact — Vehicle, 3/3
//!
//! Whenever a Vehicle you control deals combat damage to a player, that player exiles that many
//! cards from the top of their library. You may play lands from among those cards for as long as
//! they remain exiled.
//! Crew 1
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::effect::gain_in_exile;
use vellum_card::{Dealing, DealtTo, Subject};

/// The voyage counters on the exiled card, or those it had as it left exile.
const VOYAGE: Amount = Amount::Counters(this(), CounterKind::Voyage);

/// The card is still the one that was exiled. It has the ability in exile alone.
const IS_EXILED: Condition = Condition::Is(this(), Filter::Any);

pub static CARD: CardDef = card_with_shape(
    Card::CosimaGodOfTheVoyage,
    PrintedShape::CosimaGodOfTheVoyage,
    &[
        Printed::CosimaGodOfTheVoyage
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, you())).effect(&sequence(&[
                    may(you(), &exile(this())),
                    if_then(
                        if_you_do(),
                        &Effect::Keyword(&const { gain_in_exile(those(), 0) }),
                    ),
                ])),
            ])
            .grants(&[Ability::triggered(&Trigger::of(
                TriggerEvent::Enters,
                Subject::A(Filter::All(&[Filter::Types(Types::LAND), yours()])),
            ))
            .in_zones(ZoneSet::EXILE)
            .only_if(&IS_EXILED)
            .where_x()
            .effect(&sequence(&[
                may(you(), &add_counters(this(), CounterKind::Voyage, 1)),
                if_then(
                    Condition::Not(&Condition::Did),
                    &sequence(&[
                        put_onto_battlefield(&PutOnto {
                            counters: &[(CounterKind::PlusOne, VOYAGE)],
                            ..onto_battlefield(this())
                        }),
                        Effect::Draw {
                            player: you(),
                            count: VOYAGE,
                        },
                    ]),
                ),
            ]))]),
        Printed::TheOmenkeel.abilities(&[
            Ability::triggered(&Trigger::deals_damage(
                Subject::A(Filter::All(&[Filter::Subtype(Subtype::Vehicle), yours()])),
                Dealing::Combat,
                DealtTo::Player,
            ))
            .effect(&sequence(&[
                exile(top_of_library_amount(&that_player(), &Amount::Carried)),
                permit_cast(
                    you(),
                    those(),
                    Duration::Indefinite,
                    CastTerms::PLAIN.lands_alone(),
                ),
            ])),
            Ability::crew(1),
        ]),
    ],
);
