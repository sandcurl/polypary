use rune::{KeyEvent, Tx};
use rune_kit::shell;

use super::App;

const OPEN: char = 'o';
const CLOSE: char = 'w';

impl App {
    pub fn key(&mut self, key: &KeyEvent, tx: &mut Tx) -> bool {
        if key.is_command(OPEN) {
            self.ask_what_to_open(tx);

            return true;
        }

        if key.is_command(CLOSE)
            && let Some(shown) = self.shown.clone()
        {
            self.close(&shown, tx);

            return true;
        }

        if shell::is_sidebar_toggle(key) {
            self.files.panel.toggle();

            return true;
        }

        false
    }
}
