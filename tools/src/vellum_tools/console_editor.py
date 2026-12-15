"""Terminal line editor and command history for `vl console`.

Mirrors `vellum_console::History` and `vellum_console::LineEditor` so the interactive terminal
prompt shares the same history file (`console_history.txt`), ghost text, prefix history navigation,
Tab completion cycling, and Ctrl+R incremental reverse search as the in-app overlay.
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path

MAX_HISTORY_LINES = 1_000
HISTORY_FILE_NAME = "console_history.txt"


class ConsoleHistory:
    """Ordered command history mirroring `vellum_console::History`."""

    def __init__(self, max_entries: int = MAX_HISTORY_LINES) -> None:
        self.entries: list[str] = []
        self.max_entries = max_entries

    def push(self, line: str) -> None:
        if line.startswith(" ") or not line.strip() or self.max_entries == 0:
            return
        self.entries = [existing for existing in self.entries if existing != line]
        self.entries.append(line)
        if len(self.entries) > self.max_entries:
            self.entries = self.entries[-self.max_entries :]

    def newest_with_prefix(self, prefix: str) -> str | None:
        if not prefix:
            return None
        for entry in reversed(self.entries):
            if entry.startswith(prefix) and len(entry) > len(prefix):
                return entry
        return None

    def load_file(self, path: Path) -> None:
        try:
            text = path.read_text(encoding="utf-8")
        except FileNotFoundError:
            return
        for line in text.splitlines():
            self.push(line)

    def save_file(self, path: Path) -> None:
        path.parent.mkdir(parents=True, exist_ok=True)
        content = "\n".join(self.entries) + ("\n" if self.entries else "")
        path.write_text(content, encoding="utf-8")


@dataclass(frozen=True)
class CompletionItem:
    text: str
    detail: str


@dataclass(frozen=True)
class CompletionResult:
    replace_start: int
    replace_end: int
    items: list[CompletionItem]


CompleterFn = Callable[[str, int], CompletionResult]


def longest_common_prefix(values: list[str]) -> str:
    if not values:
        return ""
    prefix = values[0]
    for value in values[1:]:
        limit = min(len(prefix), len(value))
        i = 0
        while i < limit and prefix[i] == value[i]:
            i += 1
        prefix = prefix[:i]
        if not prefix:
            break
    return prefix


@dataclass
class _HistoryNav:
    prefix: str
    saved_buffer: str
    saved_cursor: int
    matches: list[int]
    pos: int


@dataclass
class _CompletionMenu:
    replace_start: int
    current_len: int
    items: list[CompletionItem]
    selected: int | None


@dataclass
class _ReverseSearch:
    query: str
    saved_buffer: str
    saved_cursor: int
    matched_index: int | None


@dataclass
class TerminalEditor:
    """Stateful terminal line editor matching `vellum_console::LineEditor` behavior."""

    history: ConsoleHistory = field(default_factory=ConsoleHistory)
    buffer: str = ""
    cursor: int = 0
    kill_ring: str = ""
    history_nav: _HistoryNav | None = None
    completion_menu: _CompletionMenu | None = None
    reverse_search: _ReverseSearch | None = None

    def _clear_transient(self) -> None:
        self.history_nav = None
        self.completion_menu = None

    def ghost_text(self, completer: CompleterFn | None = None) -> str:
        """Dim suggestion shown after the cursor when at the end of a non-empty buffer."""
        if self.reverse_search is not None or self.cursor != len(self.buffer):
            return ""
        if not self.buffer:
            return ""
        hist = self.history.newest_with_prefix(self.buffer)
        if hist is not None:
            return hist[len(self.buffer) :]
        if completer is not None:
            result = completer(self.buffer, self.cursor)
            if result.items:
                candidate = (
                    self.buffer[: result.replace_start]
                    + result.items[0].text
                    + self.buffer[result.replace_end :]
                )
                if candidate.startswith(self.buffer) and len(candidate) > len(
                    self.buffer
                ):
                    return candidate[len(self.buffer) :]
        return ""

    def insert(self, text: str) -> None:
        search = self.reverse_search
        if search is not None:
            search.query += text
            self._update_reverse_search(start_from=len(self.history.entries) - 1)
            return
        self._clear_transient()
        self.buffer = self.buffer[: self.cursor] + text + self.buffer[self.cursor :]
        self.cursor += len(text)

    def backspace(self) -> None:
        search = self.reverse_search
        if search is not None:
            search.query = search.query[:-1]
            self._update_reverse_search(start_from=len(self.history.entries) - 1)
            return
        self._clear_transient()
        if self.cursor > 0:
            self.buffer = self.buffer[: self.cursor - 1] + self.buffer[self.cursor :]
            self.cursor -= 1

    def delete(self) -> None:
        if self.reverse_search is not None:
            return
        self._clear_transient()
        if self.cursor < len(self.buffer):
            self.buffer = self.buffer[: self.cursor] + self.buffer[self.cursor + 1 :]

    def move_left(self) -> None:
        self._accept_reverse_search_to_buffer()
        self._clear_transient()
        if self.cursor > 0:
            self.cursor -= 1

    def move_right(self, completer: CompleterFn | None = None) -> None:
        if self.reverse_search is not None:
            self._accept_reverse_search_to_buffer()
            return
        self._clear_transient()
        if self.cursor < len(self.buffer):
            self.cursor += 1
        else:
            ghost = self.ghost_text(completer)
            if ghost:
                self.buffer += ghost
                self.cursor = len(self.buffer)

    def move_home(self) -> None:
        self._accept_reverse_search_to_buffer()
        self._clear_transient()
        self.cursor = 0

    def move_end(self, completer: CompleterFn | None = None) -> None:
        if self.reverse_search is not None:
            self._accept_reverse_search_to_buffer()
            return
        self._clear_transient()
        if self.cursor < len(self.buffer):
            self.cursor = len(self.buffer)
        else:
            ghost = self.ghost_text(completer)
            if ghost:
                self.buffer += ghost
                self.cursor = len(self.buffer)

    def word_left(self) -> None:
        self._accept_reverse_search_to_buffer()
        self._clear_transient()
        i = self.cursor
        while i > 0 and self.buffer[i - 1].isspace():
            i -= 1
        while i > 0 and not self.buffer[i - 1].isspace():
            i -= 1
        self.cursor = i

    def word_right(self) -> None:
        self._accept_reverse_search_to_buffer()
        self._clear_transient()
        i = self.cursor
        n = len(self.buffer)
        while i < n and self.buffer[i].isspace():
            i += 1
        while i < n and not self.buffer[i].isspace():
            i += 1
        self.cursor = i

    def kill_word_back(self) -> None:
        self._accept_reverse_search_to_buffer()
        self._clear_transient()
        end = self.cursor
        self.word_left()
        self.kill_ring = self.buffer[self.cursor : end]
        self.buffer = self.buffer[: self.cursor] + self.buffer[end:]

    def kill_to_start(self) -> None:
        self._accept_reverse_search_to_buffer()
        self._clear_transient()
        self.kill_ring = self.buffer[: self.cursor]
        self.buffer = self.buffer[self.cursor :]
        self.cursor = 0

    def kill_to_end(self) -> None:
        self._accept_reverse_search_to_buffer()
        self._clear_transient()
        self.kill_ring = self.buffer[self.cursor :]
        self.buffer = self.buffer[: self.cursor]

    def yank(self) -> None:
        if self.kill_ring:
            self.insert(self.kill_ring)

    def history_up(self) -> None:
        self._accept_reverse_search_to_buffer()
        self.completion_menu = None
        nav = self.history_nav
        if nav is None:
            prefix = self.buffer[: self.cursor]
            matches = [
                idx
                for idx in range(len(self.history.entries) - 1, -1, -1)
                if self.history.entries[idx].startswith(prefix)
            ]
            if not matches:
                return
            nav = _HistoryNav(
                prefix=prefix,
                saved_buffer=self.buffer,
                saved_cursor=self.cursor,
                matches=matches,
                pos=0,
            )
            self.history_nav = nav
        elif nav.pos + 1 < len(nav.matches):
            nav.pos += 1
        entry = self.history.entries[nav.matches[nav.pos]]
        self.buffer = entry
        self.cursor = len(entry)

    def history_down(self) -> None:
        self._accept_reverse_search_to_buffer()
        self.completion_menu = None
        nav = self.history_nav
        if nav is None:
            return
        if nav.pos > 0:
            nav.pos -= 1
            entry = self.history.entries[nav.matches[nav.pos]]
            self.buffer = entry
            self.cursor = len(entry)
        else:
            self.buffer = nav.saved_buffer
            self.cursor = nav.saved_cursor
            self.history_nav = None

    def start_or_cycle_reverse_search(self) -> None:
        self.completion_menu = None
        self.history_nav = None
        search = self.reverse_search
        if search is None:
            self.reverse_search = _ReverseSearch(
                query="",
                saved_buffer=self.buffer,
                saved_cursor=self.cursor,
                matched_index=(
                    len(self.history.entries) - 1 if self.history.entries else None
                ),
            )
            return
        if search.matched_index is not None:
            start = search.matched_index - 1
            if start >= 0:
                self._update_reverse_search(start_from=start)

    def _update_reverse_search(self, start_from: int) -> None:
        search = self.reverse_search
        if search is None:
            return
        query = search.query
        for idx in range(start_from, -1, -1):
            if query in self.history.entries[idx]:
                search.matched_index = idx
                return
        search.matched_index = None

    def _accept_reverse_search_to_buffer(self) -> None:
        search = self.reverse_search
        if search is None:
            return
        if search.matched_index is not None:
            entry = self.history.entries[search.matched_index]
            self.buffer = entry
            self.cursor = len(entry)
        else:
            self.buffer = search.saved_buffer
            self.cursor = search.saved_cursor
        self.reverse_search = None

    def cancel(self) -> None:
        """Handles Escape or Ctrl+C."""
        search = self.reverse_search
        if search is not None:
            self.buffer = search.saved_buffer
            self.cursor = search.saved_cursor
            self.reverse_search = None
            return
        if self.completion_menu is not None:
            self.completion_menu = None
            return
        self._clear_transient()
        self.buffer = ""
        self.cursor = 0

    def tab(self, completer: CompleterFn, *, backward: bool = False) -> None:
        self._accept_reverse_search_to_buffer()
        self.history_nav = None
        menu = self.completion_menu
        if menu is not None and menu.items:
            count = len(menu.items)
            if menu.selected is None:
                next_idx = count - 1 if backward else 0
            else:
                delta = -1 if backward else 1
                next_idx = (menu.selected + delta) % count
            menu.selected = next_idx
            item = menu.items[next_idx]
            start = menu.replace_start
            end = start + menu.current_len
            self.buffer = self.buffer[:start] + item.text + self.buffer[end:]
            menu.current_len = len(item.text)
            self.cursor = start + len(item.text)
            return

        result = completer(self.buffer, self.cursor)
        if not result.items:
            return
        if len(result.items) == 1:
            text = result.items[0].text
            self.buffer = (
                self.buffer[: result.replace_start]
                + text
                + self.buffer[result.replace_end :]
            )
            self.cursor = result.replace_start + len(text)
            self.completion_menu = None
            return

        lcp = longest_common_prefix([item.text for item in result.items])
        current = self.buffer[result.replace_start : result.replace_end]
        if len(lcp) > len(current):
            self.buffer = (
                self.buffer[: result.replace_start]
                + lcp
                + self.buffer[result.replace_end :]
            )
            self.cursor = result.replace_start + len(lcp)
            self.completion_menu = _CompletionMenu(
                replace_start=result.replace_start,
                current_len=len(lcp),
                items=result.items,
                selected=None,
            )
        else:
            idx = len(result.items) - 1 if backward else 0
            chosen = result.items[idx].text
            self.buffer = (
                self.buffer[: result.replace_start]
                + chosen
                + self.buffer[result.replace_end :]
            )
            self.cursor = result.replace_start + len(chosen)
            self.completion_menu = _CompletionMenu(
                replace_start=result.replace_start,
                current_len=len(chosen),
                items=result.items,
                selected=idx,
            )

    def submit(self) -> str:
        if self.reverse_search is not None:
            self._accept_reverse_search_to_buffer()
        line = self.buffer
        self.buffer = ""
        self.cursor = 0
        self._clear_transient()
        self.history.push(line)
        return line
