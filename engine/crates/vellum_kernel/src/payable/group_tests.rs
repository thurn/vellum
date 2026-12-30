//! Costs that take a group of objects beside the one the effect names.

use vellum_card::{Ability, Amount, Cost, CostAction, CostPart, Effect, Filter, Objects, Players};
use vellum_card::{Types, Zone};

use super::{Unpayable, ability};

const CREATURE: Filter = Filter::Types(Types::CREATURE);

const fn gains(amount: Amount) -> Effect {
    Effect::GainLife {
        player: Players::You,
        amount,
    }
}

/// Only a part's sole object is kept, so a part of several beside it is no obstacle unless the
/// effect names what that part's action took.
#[test]
fn an_ability_names_the_one_card_exiled_beside_a_sacrifice_of_two() {
    static EXILES: Effect = gains(Amount::ManaValue(Objects::Paid(CostAction::Exile)));
    static SACRIFICES: Effect = gains(Amount::Power(Objects::Paid(CostAction::Sacrifice)));
    static BESIDE: &[CostPart] = &[
        CostPart::sacrifice_n(CREATURE, 2),
        CostPart::exile(1, Zone::Graveyard, CREATURE),
    ];
    static BOTH_EXILED: &[CostPart] = &[
        CostPart::exile(2, Zone::Hand, CREATURE),
        CostPart::exile(1, Zone::Graveyard, CREATURE),
    ];
    let of = |parts, effect| ability(&Ability::activated(Cost::of_parts(parts)).effect(effect));
    assert_eq!(of(BESIDE, &EXILES), Ok(()));
    assert_eq!(of(BESIDE, &SACRIFICES), Err(Unpayable::Named));
    assert_eq!(of(BOTH_EXILED, &EXILES), Err(Unpayable::Named));
}
