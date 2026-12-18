story table 1600x900 desktop
// A priority that offers shortcuts shows one "Shortcut" button beside Pass, however many it offers.
// Arena has no shortcuts ("Shortcut" under "Not seen in Arena" in UI Conventions).
card "Swamp" #0 battlefield.yours.lands
card "Swamp" #1 battlefield.yours.lands
card "Mountain" #2 battlefield.yours.lands
card "Island" #3 battlefield.yours.lands
card "Kiki-Jiki, Mirror Breaker" #4 battlefield.yours.creatures
card "Pestermite" #5 battlefield.yours.creatures
card "Counterspell" #8 hand.yours
card "Plains" #20 battlefield.theirs.lands
card "Serra Angel" #21 battlefield.theirs.creatures
prompt {"id":{"session":1,"seq":7},"kind":"priority","candidates":[{"label":"Pass","option":{"kind":"pass"},"payments":[],"blocks":[],"nth":null,"targets":[]}],"resolving":null,"prompt":{"revision":0,"purpose":"priority","part":"pick","title":"","words":{"confirm":"","counted":"","decline":"Pass","yes":"","no":"","auto":"","cancel":"Cancel","piles":["",""]},"count":null,"about":[],"from":null,"marks":[],"previews":[],"buttons":[{"id":{"kind":"decline"},"label":"Pass","caption":"","enabled":true,"primary":true},{"id":{"kind":"passOn"},"label":"To End","caption":"","enabled":true,"primary":false}],"body":{"shape":"pick","tray":[],"least":0,"most":1,"picked":[],"warned":[]}},"passTo":{"kind":"step","step":"end"},"passOn":{"kind":"step","step":"end"},"source":null,"halt":false,"cancellable":false,"undo":0,"undoDepth":0,"refused":[],"shortcuts":[{"offer":0,"card":"Exquisite Blood","summary":"Sanguine Bond and Exquisite Blood answer each other: each life you gain makes an opponent lose that much, until they lose.","outcome":{"kind":"win"}},{"offer":1,"card":"Kiki-Jiki, Mirror Breaker","summary":"Kiki-Jiki copies Pestermite, and the copy untaps Kiki-Jiki: each iteration makes one hasty 2/1 flier.","outcome":{"kind":"times","default":1000,"max":1000000}}]}
action still
