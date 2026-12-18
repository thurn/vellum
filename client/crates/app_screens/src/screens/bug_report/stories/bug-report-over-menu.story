story table 1728x1117 desktop
// The Report bug window over the main menu, in a MacBook Pro's window: its text field lies
// over the menu's Single Player button and keeps its own face and border. The app draws the
// window over the frame held beneath it, which `vellum_render`'s `over_under` tests cover.
message {"kind":"event","event":"vellum-client-open","payload":"start"}
action still
action key Cmd+B
action still
action key Space
action still
action press field "description"
action still
