//! Echo abilities whose cost is a generic amount ([`CostPart::GenericFor`]).

use vellum_card::{Ability, Amount, Cost, CostPart, Effect, Players};

use super::{Unpayable, ability};

#[test]
fn echo_accepts_generic_for_amount_and_activated_ability_still_refuses_it() {
    static ECHO_LIFE: CostPart = CostPart::GenericFor(&Amount::Life(Players::You));
    static ACTIVATED: Ability = Ability::activated(Cost::part(&ECHO_LIFE)).effect(&Effect::Draw {
        player: Players::You,
        count: Amount::Fixed(1),
    });

    let echo = Ability::echo_cost(Cost::part(&ECHO_LIFE));
    assert_eq!(ability(&echo), Ok(()));
    assert_eq!(ability(&ACTIVATED), Err(Unpayable::Part(ECHO_LIFE)));
}
