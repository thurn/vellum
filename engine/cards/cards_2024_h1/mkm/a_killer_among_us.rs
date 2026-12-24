// Generated from the card store by `just card header`: notes go below the end marker.
//! A Killer Among Us {4}{G}
//! Enchantment
//!
//! When this enchantment enters, create a 1/1 white Human creature token, a 1/1 blue Merfolk
//! creature token, and a 1/1 red Goblin creature token. Then secretly choose Human, Merfolk, or
//! Goblin.
//! Sacrifice this enchantment, Reveal the creature type you chose: If target attacking creature
//! token is the chosen type, put three +1/+1 counters on it and it gains deathtouch until end of
//! turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMAN: CardDef = Token::HumanToken.card();
static MERFOLK: CardDef = Token::MerfolkToken.card();
static GOBLIN: CardDef = Token::GoblinToken.card();

const ATTACKING_CREATURE_TOKEN: Filter =
    Filter::All(&[Filter::Attacking, creature(), Filter::Token]);

pub static CARD: CardDef = Printed::AKillerAmongUs
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &HUMAN, 1),
            create_tokens(you(), &MERFOLK, 1),
            create_tokens(you(), &GOBLIN, 1),
            Effect::Choice(ChoiceEffect::ChooseSecretly {
                kind: ChosenKind::CreatureType,
                among: &[Subtype::Human, Subtype::Merfolk, Subtype::Goblin],
            }),
        ])),
        Ability::activated(Cost::of_parts(&[
            CostPart::SACRIFICE,
            CostPart::REVEAL_CHOICE,
        ]))
        .target(&TargetSpec::permanent(ATTACKING_CREATURE_TOKEN))
        .effect(&if_then(
            Condition::Is(target(), Filter::Chosen(ChosenKind::CreatureType)),
            &sequence(&[
                add_counters(target(), CounterKind::PlusOne, 3),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                    Duration::EndOfTurn,
                ),
            ]),
        )),
    ])
    .card()
    .creating(&[&HUMAN, &MERFOLK, &GOBLIN]);
