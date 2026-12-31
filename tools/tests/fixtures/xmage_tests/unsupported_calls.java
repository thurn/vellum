package org.mage.test.cards.fixtures;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.abilities.common.SimpleStaticAbility;
import mage.abilities.effects.common.InfoEffect;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class UnsupportedCallsTest extends CardTestPlayerBase {

    @Test
    public void testCustomCardLoopAndAlias() {
        addCustomCardWithAbility("Test Lifegain", playerA, new SimpleStaticAbility(new InfoEffect("test")));
        for (int i = 0; i < 3; i++) {
            addCard(Zone.HAND, playerA, "Mountain");
        }
        addCard(Zone.BATTLEFIELD, playerB, "Silvercoat Lion@lion");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.HAND, playerA, "Lightning Bolt");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Bolt", playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerB, 17);
    }
}
