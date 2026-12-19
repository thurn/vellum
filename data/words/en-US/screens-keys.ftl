### The words that name a key, and what each keyboard shortcut does, as the Settings card's
### Input section and the menus' key hints list them.
###
### The rules at the top of screens.ftl hold here.

# Composed: the name of the Control key. `$mac` is 1 on the Mac and 0 elsewhere.
screen-key-control = Ctrl
# Composed: the Option key on the Mac, which is Alt elsewhere.
screen-key-option =
    { $mac ->
        [1] Option
       *[other] Alt
    }
# Composed: the name of the Shift key.
screen-key-shift = Shift
# Composed: the Command key on the Mac, which is Meta elsewhere.
screen-key-command =
    { $mac ->
        [1] Cmd
       *[other] Meta
    }

# Composed: the name of each key that is a word. A letter, a digit or a symbol is shown as the
# binding writes it.
screen-key-space = Space
# Composed: as `screen-key-space`.
screen-key-tab = Tab
# Composed: as `screen-key-space`.
screen-key-escape = Escape
# Composed: as `screen-key-space`.
screen-key-return = Return
# Composed: as `screen-key-space`.
screen-key-enter = Enter
# Composed: as `screen-key-space`.
screen-key-backspace = Backspace
# Composed: as `screen-key-space`.
screen-key-delete = Delete
# Composed: as `screen-key-space`.
screen-key-forward-delete = ForwardDelete
# Composed: as `screen-key-space`.
screen-key-arrow-up = ArrowUp
# Composed: as `screen-key-space`.
screen-key-arrow-down = ArrowDown
# Composed: as `screen-key-space`.
screen-key-arrow-left = ArrowLeft
# Composed: as `screen-key-space`.
screen-key-arrow-right = ArrowRight
# Composed: as `screen-key-space`.
screen-key-home = Home
# Composed: as `screen-key-space`.
screen-key-end = End
# Composed: as `screen-key-space`.
screen-key-page-up = PageUp
# Composed: as `screen-key-space`.
screen-key-page-down = PageDown

# Composed: what each shortcut does, as the Input section lists it beside its keys.
screen-shortcut-save-report = Save report

# Composed: as `screen-shortcut-save-report`.
screen-shortcut-press-primary = Press the primary button
