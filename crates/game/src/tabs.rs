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
    pub scroll: usize,
    pub editor_lines: Vec<String>,
    pub editor_path: String,
    pub web_url: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_navigation_wraps() {
        assert_eq!(Tab::Terminal.next(), Tab::AiChat);
        assert_eq!(Tab::Settings.next(), Tab::Terminal);
        assert_eq!(Tab::Terminal.prev(), Tab::Settings);
    }
}
