// Generated from the card store by `just card header`: notes go below the end marker.
//! The Book of Vile Darkness {B}{B}{B}
//! Legendary Artifact — Book
//!
//! At the beginning of your end step, if you lost 2 or more life this turn, create a 2/2 black
//! Zombie creature token.
//! {T}, Exile The Book of Vile Darkness and artifacts you control named Eye of Vecna and Hand of
//! Vecna: Create Vecna, a legendary 8/8 black Zombie God creature token with indestructible and all
//! triggered abilities of the exiled cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE: CardDef = Token::ZombieToken.card();

static LENT: Lent = Lent {
    from: LentFrom::ExiledWithThis(Filter::Any),
    which: Lends::Triggered,
};

static LEND_TRIGGERS: LayerSpec = LayerSpec {
    affected: Objects::This,
    condition: None,
    modifications: &[Modification::Lend(&LENT)],
};

static VECNA: CardDef = Token::Vecna
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[Ability::static_ability(&LEND_TRIGGERS)])
    .card();

static EYE: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Whose(&Players::You),
    Filter::Named("Eye of Vecna"),
]);

static HAND: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Whose(&Players::You),
    Filter::Named("Hand of Vecna"),
]);

pub static CARD: CardDef = Printed::TheBookOfVileDarkness
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeLost, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&create_tokens(you(), &ZOMBIE, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::This(CostAction::Exile),
            CostPart::exile(1, Zone::Battlefield, EYE),
            CostPart::exile(1, Zone::Battlefield, HAND),
        ]))
        .effect(&create_tokens(you(), &VECNA, 1)),
    ])
    .card()
    .creating(&[&ZOMBIE, &VECNA]);
