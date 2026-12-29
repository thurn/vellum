// Generated from the card store by `just card header`: notes go below the end marker.
//! Psemilla, Meletian Poet {2}{W}
//! Legendary Creature — Human Bard, 1/1
//!
//! Whenever you cast your first enchantment spell each turn, create a 2/2 white Nymph enchantment
//! creature token.
//! At the beginning of each combat, if you control five or more enchantments, Psemilla gets +4/+4
//! and gains lifelink until end of turn. (Damage dealt by this creature also causes you to gain
//! that much life.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static NYMPH: CardDef = unprinted_token(
    "Nymph Token",
    Supertypes::NONE,
    Types::CREATURE.union(Types::ENCHANTMENT),
    Subtypes::of(&[Subtype::Nymph]),
    Colors::WHITE,
    Some((2, 2)),
)
.card();

pub static CARD: CardDef = Printed::PsemillaMeletianPoet
    .abilities(&[
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Types(Types::ENCHANTMENT))
                .numbered(CastNumber::ByCasterMatching(1)),
        )
        .effect(&create_tokens(you(), &NYMPH, 1)),
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachPlayer,
        ))
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(5),
        ))
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(4, 4),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&NYMPH]);
