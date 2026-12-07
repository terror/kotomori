use super::*;

#[test]
fn resize_redraws_while_idle() -> Result {
  Test::new()
    .resize(SCREEN_ROWS, 30)
    .expect_screen_contains("Type a prompt. Press Ctrl-\nC to quit.")
    .run()
}
