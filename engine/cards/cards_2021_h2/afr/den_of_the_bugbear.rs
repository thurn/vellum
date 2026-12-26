// Generated from the card store by `just card header`: notes go below the end marker.
//! Den of the Bugbear
//! Land
//!
//! If you control two or more other lands, this land enters tapped.
//! {T}: Add {R}.
//! {3}{R}: Until end of turn, this land becomes a 3/2 red Goblin creature with "Whenever this
//! creature attacks, create a 1/1 red Goblin creature token that's tapped and attacking." It's
//! still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Den of the Bugbear
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::DenOfTheBugbear
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED).only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::mana(mana("{3}{R}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(2)),
                Modification::SetColors(Colors::RED),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Goblin),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .grants(&[whenever_attacks(&create_attacking_tokens(
        you(),
        &GOBLIN,
        1,
        each_opponent(),
    ))])
    .card()
    .creating(&[&GOBLIN]);
