#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Terminal,
    AiChat,
    FriendChat,
    Editor,
    Web,
    Settings,
}

pub const TAB_ORDER: [Tab; 6] = [
    Tab::Terminal,
    Tab::AiChat,
    Tab::FriendChat,
    Tab::Editor,
    Tab::Web,
    Tab::Settings,
];

impl Tab {
    pub fn title(self) -> &'static str {
        match self {
            Tab::Terminal => "Терминал",
            Tab::AiChat => "AI-чат",
            Tab::FriendChat => "Друг",
            Tab::Editor => "Редактор",
            Tab::Web => "WEB",
            Tab::Settings => "Настройки",
        }
    }

    pub fn next(self) -> Self {
        let index = TAB_ORDER.iter().position(|t| *t == self).unwrap_or(0);
        TAB_ORDER[(index + 1) % TAB_ORDER.len()]
    }

    pub fn prev(self) -> Self {
        let index = TAB_ORDER.iter().position(|t| *t == self).unwrap_or(0);
        TAB_ORDER[(index + TAB_ORDER.len() - 1) % TAB_ORDER.len()]
    }
}

#[derive(Debug, Default)]
pub struct Tabs {
    pub input: String,
    pub ai_input: String,
    pub friend_input: String,
    pub settings_key_input: String,
    pub editing_api_key: bool,
    pub scroll: usize,
    pub ai_scroll: usize,
    pub friend_scroll: usize,
    pub web_scroll: u16,
    pub editor_lines: Vec<String>,
    pub editor_cursor: (usize, usize),
    pub editor_path: String,
    pub web_url: String,
    pub history_index: Option<usize>,
    pub history_draft: String,
}

impl Tabs {
    pub fn editor_clamp_cursor(&mut self) {
        let last = self.editor_lines.len().saturating_sub(1);
        self.editor_cursor.0 = self.editor_cursor.0.min(last);
        let col = self
            .editor_lines
            .get(self.editor_cursor.0)
            .map(|l| l.chars().count())
            .unwrap_or(0);
        self.editor_cursor.1 = self.editor_cursor.1.min(col);
    }

    pub fn editor_reset_cursor(&mut self) {
        self.editor_cursor = (0, 0);
    }

    pub fn editor_move_up(&mut self) {
        self.editor_cursor.0 = self.editor_cursor.0.saturating_sub(1);
        self.editor_clamp_cursor();
    }

    pub fn editor_move_down(&mut self) {
        self.editor_cursor.0 = self.editor_cursor.0.saturating_add(1);
        self.editor_clamp_cursor();
    }

    pub fn editor_move_left(&mut self) {
        self.editor_cursor.1 = self.editor_cursor.1.saturating_sub(1);
        self.editor_clamp_cursor();
    }

    pub fn editor_move_right(&mut self) {
        self.editor_cursor.1 = self.editor_cursor.1.saturating_add(1);
        self.editor_clamp_cursor();
    }

    pub fn editor_home(&mut self) {
        self.editor_cursor.1 = 0;
    }

    pub fn editor_end(&mut self) {
        self.editor_cursor.1 = self
            .editor_lines
            .get(self.editor_cursor.0)
            .map(|l| l.chars().count())
            .unwrap_or(0);
    }

    pub fn editor_insert(&mut self, c: char) {
        self.editor_clamp_cursor();
        if let Some(line) = self.editor_lines.get_mut(self.editor_cursor.0) {
            let idx = line
                .char_indices()
                .nth(self.editor_cursor.1)
                .map(|(i, _)| i)
                .unwrap_or(line.len());
            line.insert(idx, c);
            self.editor_cursor.1 += 1;
        }
    }

    pub fn editor_enter(&mut self) {
        self.editor_clamp_cursor();
        let (row, col) = self.editor_cursor;
        let rest = if let Some(line) = self.editor_lines.get_mut(row) {
            let idx = line
                .char_indices()
                .nth(col)
                .map(|(i, _)| i)
                .unwrap_or(line.len());
            line.split_off(idx)
        } else {
            String::new()
        };
        self.editor_lines.insert(row + 1, rest);
        self.editor_cursor = (row + 1, 0);
    }

    pub fn editor_backspace(&mut self) {
        self.editor_clamp_cursor();
        let (row, col) = self.editor_cursor;
        if col > 0 {
            if let Some(line) = self.editor_lines.get_mut(row) {
                let idx = line
                    .char_indices()
                    .nth(col - 1)
                    .map(|(i, _)| i)
                    .unwrap_or(line.len());
                line.remove(idx);
                self.editor_cursor.1 -= 1;
            }
        } else if row > 0 {
            let rest = self.editor_lines.remove(row);
            let prev_len = self.editor_lines[row - 1].chars().count();
            self.editor_lines[row - 1].push_str(&rest);
            self.editor_cursor = (row - 1, prev_len);
        }
    }

    pub fn editor_delete(&mut self) {
        self.editor_clamp_cursor();
        let (row, col) = self.editor_cursor;
        if let Some(line) = self.editor_lines.get_mut(row) {
            let idx = line
                .char_indices()
                .nth(col)
                .map(|(i, _)| i)
                .unwrap_or(line.len());
            if idx < line.len() {
                line.remove(idx);
                return;
            }
        }
        if row + 1 < self.editor_lines.len() {
            let rest = self.editor_lines.remove(row + 1);
            if let Some(current) = self.editor_lines.get_mut(row) {
                current.push_str(&rest);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_cursor_navigation_and_editing() {
        let mut t = Tabs {
            editor_lines: vec!["abc".into(), "de".into()],
            editor_cursor: (0, 3),
            ..Tabs::default()
        };
        t.editor_insert('X');
        assert_eq!(t.editor_lines[0], "abcX");
        t.editor_move_left();
        t.editor_backspace();
        assert_eq!(t.editor_lines[0], "abX");
        t.editor_move_down();
        assert_eq!(t.editor_cursor, (1, 2));
        t.editor_end();
        t.editor_enter();
        assert_eq!(t.editor_lines.len(), 3);
        t.editor_delete();
        assert_eq!(t.editor_lines[2], "");
        t.editor_reset_cursor();
        assert_eq!(t.editor_cursor, (0, 0));
    }

    #[test]
    fn tab_navigation_wraps() {
        assert_eq!(Tab::Terminal.next(), Tab::AiChat);
        assert_eq!(Tab::Settings.next(), Tab::Terminal);
        assert_eq!(Tab::Terminal.prev(), Tab::Settings);
    }
}
