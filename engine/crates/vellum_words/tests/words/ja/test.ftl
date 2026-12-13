# Japanese messages for the formatter's six-locale test. `prompt-pass` is left out, so the
# fallback test finds it in English.
prompt-discard-cards =
    { $count ->
       *[other] カードを{ $count }枚捨てる。
    }
hud-notices-game = 第{ NUMBER($number) }ゲーム
log-plays-first = { LIST($player, $cause, $most) }が先攻
error-cause = 保存できませんでした：{ $cause }
hud-library = ライブラリー
