// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulcipher Board {1}{U}
//! Artifact
//!
//! This artifact enters with three omen counters on it.
//! {1}{U}, {T}: Look at the top two cards of your library. Put one of them into your graveyard.
//! Whenever a creature card is put into your graveyard from anywhere, remove an omen counter from
//! this artifact. Then if it has no omen counters on it, transform it.
//!
//! Cipherbound Spirit
//! Creature — Spirit, 3/2
//!
//! Flying
//! This creature can block only creatures with flying.
//! {3}{U}: Draw two cards, then discard a card.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OMENS: Amount = Amount::Counters(Objects::This, CounterKind::Omen);
const CREATURE_CARD_BINNED: Trigger = Trigger::of(
    TriggerEvent::PutIntoGraveyard { from: None },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
)
.whose(Players::You);

pub static CARD: CardDef = card_with_shape(
    Card::SoulcipherBoard,
    PrintedShape::SoulcipherBoard,
    &[
        Printed::SoulcipherBoard.abilities(&[
            Ability::replacing(&Replacement::enters_with_counters(
                CounterKind::Omen,
                &Amount::Fixed(3),
            )),
            Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP])).effect(&Effect::Dig {
                player: you(),
                library: None,
                look: Amount::Fixed(2),
                take: Taken::None,
                top: 1,
                top_optional: false,
                rest: LibraryRest::Graveyard,
            }),
            Ability::triggered(&CREATURE_CARD_BINNED).effect(&sequence(&[
                remove_counters(this(), CounterKind::Omen, 1),
                if_then(
                    Condition::Compare(OMENS, Comparison::Equal, Amount::Fixed(0)),
                    &transform(this()),
                ),
            ])),
        ]),
        Printed::CipherboundSpirit
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::rule_change(&RuleChange {
                    players: Players::You,
                    what: Governed::BlocksOnly {
                        blockers: Objects::This,
                        attackers: &Filter::Keywords(Keywords::FLYING),
                    },
                    when: When::AsUsual,
                }),
                Ability::activated(Cost::mana(mana("{3}{U}")))
                    .effect(&sequence(&[draw(you(), 2), discard(you(), 1)])),
            ]),
    ],
);
