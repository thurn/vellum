// Generated from the card store by `just card header`: notes go below the end marker.
//! Catharsis {4}{R/W}{R/W}
//! Creature — Elemental Incarnation, 3/4
//!
//! When this creature enters, if {W}{W} was spent to cast it, create two 1/1 green and white
//! Kithkin creature tokens.
//! When this creature enters, if {R}{R} was spent to cast it, creatures you control get +1/+1 and
//! gain haste until end of turn.
//! Evoke {R/W}{R/W} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Catharsis
static KITHKIN: CardDef = Token::KithkinToken.card();

pub static CARD: CardDef = Printed::Catharsis
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::SpentMana(mana("{W}{W}")))
            .effect(&create_tokens(you(), &KITHKIN, 2)),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::SpentMana(mana("{R}{R}")))
            .effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{R/W}{R/W}"),
        parts: &[],
    }])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card()
    .creating(&[&KITHKIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EVOKE: Action = Action::Cast {
        player: P0,
        card: Card::Catharsis,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Catharsis evoked with one white and one red triggers neither ability")
            .battlefield(P0, &[Card::Plains, Card::Mountain])
            .hand(P0, &[Card::Catharsis])
            .actions(&[
                EVOKE,
                Resolve,
                Resolve,
                ME.controls(Token::KithkinToken.name, 0),
                ME.has(Zone::Graveyard, Card::Catharsis, 1),
            ]),
        Scenario::new("Catharsis evoked with two white creates two Kithkin tokens")
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .hand(P0, &[Card::Catharsis])
            .actions(&[
                EVOKE,
                Resolve,
                ME.answers(
                    DecisionKind::TriggerOrder,
                    Pick::Trigger {
                        card: Card::Catharsis,
                        ability: 0,
                    },
                ),
                Resolve,
                Resolve,
                ME.controls(Token::KithkinToken.name, 2),
                ME.has(Zone::Graveyard, Card::Catharsis, 1),
            ]),
        Scenario::new("Catharsis cast with two white and two red triggers both abilities")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::Catharsis])
            .actions(&[
                ME.casts(Card::Catharsis),
                ME.tapped(Card::Plains, 2),
                ME.tapped(Card::Mountain, 2),
                ME.tapped(Card::Forest, 2),
                Resolve,
                ME.answers(
                    DecisionKind::TriggerOrder,
                    Pick::Trigger {
                        card: Card::Catharsis,
                        ability: 0,
                    },
                ),
                Resolve,
                Resolve,
                ME.controls(Token::KithkinToken.name, 2),
                ME.controls(Card::Catharsis, 1),
            ]),
    ];
}
