// Generated from the card store by `just card header`: notes go below the end marker.
//! Basri Ket {1}{W}{W}
//! Legendary Planeswalker — Basri, loyalty 3
//!
//! +1: Put a +1/+1 counter on up to one target creature. It gains indestructible until end of turn.
//! −2: Whenever one or more nontoken creatures attack this turn, create that many 1/1 white Soldier
//! creature tokens that are tapped and attacking.
//! −6: You get an emblem with "At the beginning of combat on your turn, create a 1/1 white Soldier
//! creature token, then put a +1/+1 counter on each creature you control."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Basri Ket
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static EMBLEM: CardDef = card(
    "Basri Ket Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::BeginningOfCombat,
        Players::You,
    ))
    .effect(&sequence(&[
        create_tokens(you(), &SOLDIER, 1),
        add_counters(
            permanents(creature_you_control()),
            CounterKind::PlusOne,
            1,
        ),
    ]))])],
)
.creating(&[&SOLDIER]);

pub static CARD: CardDef = Printed::BasriKet
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::loyalty(-2).effect(&grant_trigger(3)),
        Ability::loyalty(-6).effect(&get_emblem(you(), &EMBLEM)),
        Ability::triggered(
            &Trigger::attack_with(
                Players::EachPlayer,
                Filter::All(&[Filter::Types(Types::CREATURE), nontoken()]),
                Declared::at_least(1),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&create_tokens_arriving(
            you(),
            &SOLDIER,
            Amount::ThatMany,
            Arrival::attacking(each_opponent()),
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(3).says_you_at(&[0]).joined(&[Join::Then]),
    ])
    .card()
    .creating(&[&EMBLEM, &SOLDIER]);
