// Generated from the card store by `just card header`: notes go below the end marker.
//! Path to the World Tree {1}{G}
//! Enchantment
//!
//! When this enchantment enters, search your library for a basic land card, reveal it, put it into
//! your hand, then shuffle.
//! {2}{W}{U}{B}{R}{G}, Sacrifice this enchantment: You gain 2 life and draw two cards. Target
//! opponent loses 2 life. This enchantment deals 2 damage to up to one target creature. You create
//! a 2/2 green Bear creature token.
// End of the generated card header.
// Provisional (unread a6404596e220, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Path to the World Tree
static BEAR: CardDef = Token::BearToken.card();

pub static CARD: CardDef = Printed::PathToTheWorldTree
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        )),
        Ability::activated(Cost::of(mana("{2}{W}{U}{B}{R}{G}"), &[CostPart::SACRIFICE]))
            .targeting(&[
                TargetSpec::opponent(),
                TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
            ])
            .effect(&sequence(&[
                gain_life(you(), 2),
                draw(you(), 2),
                lose_life(target_player(), 2),
                Effect::DealDamage {
                    to: Recipients::Permanents(nth_target(1)),
                    amount: Amount::Fixed(2),
                },
                create_tokens(you(), &BEAR, 1),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)]),
        Wording::of(1)
            .says_you_at(&[4])
            .joined(&[Join::And, Join::Stop, Join::Stop, Join::Stop])
            .refers(&[(1, Reference::Name)]),
    ])
    .card()
    .creating(&[&BEAR]);
