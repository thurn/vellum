story table 1600x900 desktop
// The Propose Shortcut modal with three offers. The first is selected, and its three options
// list their alternatives, the ones that don't work disabled. The body scrolls.
card "Swamp" #0 battlefield.yours.lands
card "Swamp" #1 battlefield.yours.lands
card "Mountain" #2 battlefield.yours.lands
card "Island" #3 battlefield.yours.lands
card "Kiki-Jiki, Mirror Breaker" #4 battlefield.yours.creatures
card "Pestermite" #5 battlefield.yours.creatures
card "Counterspell" #8 hand.yours
card "Plains" #20 battlefield.theirs.lands
card "Serra Angel" #21 battlefield.theirs.creatures
prompt {"id":{"session":1,"seq":7},"kind":"priority","candidates":[{"label":"Pass","option":{"kind":"pass"},"payments":[],"blocks":[],"nth":null,"targets":[]}],"resolving":null,"prompt":{"revision":0,"purpose":"priority","part":"pick","title":"","words":{"confirm":"","counted":"","decline":"Pass","yes":"","no":"","auto":"","cancel":"Cancel","piles":["",""]},"count":null,"about":[],"from":null,"marks":[],"previews":[],"buttons":[{"id":{"kind":"decline"},"label":"Pass","caption":"","enabled":true,"primary":true},{"id":{"kind":"passOn"},"label":"To End","caption":"","enabled":true,"primary":false}],"body":{"shape":"pick","tray":[],"least":0,"most":1,"picked":[],"warned":[]}},"passTo":{"kind":"step","step":"end"},"passOn":{"kind":"step","step":"end"},"source":null,"halt":false,"cancellable":false,"undo":0,"undoDepth":0,"refused":[],"shortcuts":[{"offer":1,"card":"Kiki-Jiki, Mirror Breaker","summary":"Kiki-Jiki copies Pestermite, and the copy untaps Kiki-Jiki: each iteration makes one hasty 2/1 flier.","outcome":{"kind":"times","default":1000,"max":1000000},"options":[{"label":"Copy","alternatives":[{"label":"Pestermite","works":true},{"label":"Deceiver Exarch","works":true},{"label":"Zealous Conscripts","works":false}]},{"label":"Untap","alternatives":[{"label":"Kiki-Jiki, Mirror Breaker","works":true},{"label":"Island","works":false}]},{"label":"Copies","alternatives":[{"label":"Attack with every copy","works":true},{"label":"Keep them home","works":true}]}]},{"offer":0,"card":"Exquisite Blood","summary":"Sanguine Bond and Exquisite Blood answer each other: each life you gain makes an opponent lose that much, until they lose.","outcome":{"kind":"win"}},{"offer":2,"card":"Heliod, Sun-Crowned","summary":"Walking Ballista pings an opponent, Heliod's lifelink puts a +1/+1 counter back on it, and it pings again.","outcome":{"kind":"win"}}]}
action still
action press button "Shortcut"
action still
