use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    En,
    Ru,
}

impl Lang {
    pub fn other(self) -> Lang {
        match self {
            Lang::En => Lang::Ru,
            Lang::Ru => Lang::En,
        }
    }
}

#[derive(Default)]
struct Table {
    by_key: HashMap<(u16, bool), char>,
    by_char: HashMap<char, (u16, bool)>,
}

impl Table {
    fn new(rows: &[(u16, char, char)]) -> Table {
        let mut t = Table::default();
        for &(k, lo, hi) in rows {
            t.by_key.insert((k, false), lo);
            t.by_key.insert((k, true), hi);
        }
        // Chars on several keys: unshifted wins, then earlier row wins.
        for shift in [false, true] {
            for &(k, lo, hi) in rows {
                t.by_char
                    .entry(if shift { hi } else { lo })
                    .or_insert((k, shift));
            }
        }
        t
    }
}

pub struct KeyMap {
    en: Table,
    ru: Table,
}

impl KeyMap {
    /// rows: (keycode, unshifted char, shifted char). Built at runtime by crates/mac via UCKeyTranslate.
    pub fn new(en: &[(u16, char, char)], ru: &[(u16, char, char)]) -> KeyMap {
        KeyMap {
            en: Table::new(en),
            ru: Table::new(ru),
        }
    }

    fn table(&self, lang: Lang) -> &Table {
        match lang {
            Lang::En => &self.en,
            Lang::Ru => &self.ru,
        }
    }

    pub fn char_for(&self, lang: Lang, keycode: u16, shift: bool) -> Option<char> {
        self.table(lang).by_key.get(&(keycode, shift)).copied()
    }

    pub fn key_for(&self, lang: Lang, ch: char) -> Option<(u16, bool)> {
        self.table(lang).by_char.get(&ch).copied()
    }

    /// Char-by-char via physical key. Unmapped chars pass through unchanged.
    pub fn convert(&self, text: &str, from: Lang, to: Lang) -> String {
        text.chars()
            .map(|c| {
                self.key_for(from, c)
                    .and_then(|(k, s)| self.char_for(to, k, s))
                    .unwrap_or(c)
            })
            .collect()
    }

    /// Fixtures matching macOS ABC + Russian.
    pub fn us_russian() -> KeyMap {
        KeyMap::new(US, RU_MAC)
    }

    /// Fixtures matching macOS ABC + RussianWin.
    pub fn us_russian_pc() -> KeyMap {
        KeyMap::new(US, RU_PC)
    }
}

// com.apple.keylayout.ABC: dumped via UCKeyTranslate on macOS 26 (ISO keyboard type). Rows: (keycode, unshifted, shifted).
const US: &[(u16, char, char)] = &[
    (0, 'a', 'A'),
    (1, 's', 'S'),
    (2, 'd', 'D'),
    (3, 'f', 'F'),
    (4, 'h', 'H'),
    (5, 'g', 'G'),
    (6, 'z', 'Z'),
    (7, 'x', 'X'),
    (8, 'c', 'C'),
    (9, 'v', 'V'),
    (10, '§', '±'),
    (11, 'b', 'B'),
    (12, 'q', 'Q'),
    (13, 'w', 'W'),
    (14, 'e', 'E'),
    (15, 'r', 'R'),
    (16, 'y', 'Y'),
    (17, 't', 'T'),
    (18, '1', '!'),
    (19, '2', '@'),
    (20, '3', '#'),
    (21, '4', '$'),
    (22, '6', '^'),
    (23, '5', '%'),
    (24, '=', '+'),
    (25, '9', '('),
    (26, '7', '&'),
    (27, '-', '_'),
    (28, '8', '*'),
    (29, '0', ')'),
    (30, ']', '}'),
    (31, 'o', 'O'),
    (32, 'u', 'U'),
    (33, '[', '{'),
    (34, 'i', 'I'),
    (35, 'p', 'P'),
    (37, 'l', 'L'),
    (38, 'j', 'J'),
    (39, '\'', '"'),
    (40, 'k', 'K'),
    (41, ';', ':'),
    (42, '\\', '|'),
    (43, ',', '<'),
    (44, '/', '?'),
    (45, 'n', 'N'),
    (46, 'm', 'M'),
    (47, '.', '>'),
    (50, '`', '~'),
];

// com.apple.keylayout.Russian: dumped via UCKeyTranslate on macOS 26 (ISO keyboard type). Rows: (keycode, unshifted, shifted).
const RU_MAC: &[(u16, char, char)] = &[
    (0, 'ф', 'Ф'),
    (1, 'ы', 'Ы'),
    (2, 'в', 'В'),
    (3, 'а', 'А'),
    (4, 'р', 'Р'),
    (5, 'п', 'П'),
    (6, 'я', 'Я'),
    (7, 'ч', 'Ч'),
    (8, 'с', 'С'),
    (9, 'м', 'М'),
    (10, '>', '<'),
    (11, 'и', 'И'),
    (12, 'й', 'Й'),
    (13, 'ц', 'Ц'),
    (14, 'у', 'У'),
    (15, 'к', 'К'),
    (16, 'н', 'Н'),
    (17, 'е', 'Е'),
    (18, '1', '!'),
    (19, '2', '"'),
    (20, '3', '№'),
    (21, '4', '%'),
    (22, '6', ','),
    (23, '5', ':'),
    (24, '=', '+'),
    (25, '9', '('),
    (26, '7', '.'),
    (27, '-', '_'),
    (28, '8', ';'),
    (29, '0', ')'),
    (30, 'ъ', 'Ъ'),
    (31, 'щ', 'Щ'),
    (32, 'г', 'Г'),
    (33, 'х', 'Х'),
    (34, 'ш', 'Ш'),
    (35, 'з', 'З'),
    (37, 'д', 'Д'),
    (38, 'о', 'О'),
    (39, 'э', 'Э'),
    (40, 'л', 'Л'),
    (41, 'ж', 'Ж'),
    (42, 'ё', 'Ё'),
    (43, 'б', 'Б'),
    (44, '/', '?'),
    (45, 'т', 'Т'),
    (46, 'ь', 'Ь'),
    (47, 'ю', 'Ю'),
    (50, ']', '['),
];

// com.apple.keylayout.RussianWin: dumped via UCKeyTranslate on macOS 26 (ISO keyboard type). Rows: (keycode, unshifted, shifted).
const RU_PC: &[(u16, char, char)] = &[
    (0, 'ф', 'Ф'),
    (1, 'ы', 'Ы'),
    (2, 'в', 'В'),
    (3, 'а', 'А'),
    (4, 'р', 'Р'),
    (5, 'п', 'П'),
    (6, 'я', 'Я'),
    (7, 'ч', 'Ч'),
    (8, 'с', 'С'),
    (9, 'м', 'М'),
    (10, 'ё', 'Ё'),
    (11, 'и', 'И'),
    (12, 'й', 'Й'),
    (13, 'ц', 'Ц'),
    (14, 'у', 'У'),
    (15, 'к', 'К'),
    (16, 'н', 'Н'),
    (17, 'е', 'Е'),
    (18, '1', '!'),
    (19, '2', '"'),
    (20, '3', '№'),
    (21, '4', ';'),
    (22, '6', ':'),
    (23, '5', '%'),
    (24, '=', '+'),
    (25, '9', '('),
    (26, '7', '?'),
    (27, '-', '_'),
    (28, '8', '*'),
    (29, '0', ')'),
    (30, 'ъ', 'Ъ'),
    (31, 'щ', 'Щ'),
    (32, 'г', 'Г'),
    (33, 'х', 'Х'),
    (34, 'ш', 'Ш'),
    (35, 'з', 'З'),
    (37, 'д', 'Д'),
    (38, 'о', 'О'),
    (39, 'э', 'Э'),
    (40, 'л', 'Л'),
    (41, 'ж', 'Ж'),
    (42, '\\', '/'),
    (43, 'б', 'Б'),
    (44, '.', ','),
    (45, 'т', 'Т'),
    (46, 'ь', 'Ь'),
    (47, 'ю', 'Ю'),
    (50, ']', '['),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        for km in [KeyMap::us_russian(), KeyMap::us_russian_pc()] {
            let c = |s, f, t| km.convert(s, f, t);
            assert_eq!(c("ghbdtn", Lang::En, Lang::Ru), "привет");
            assert_eq!(c("Ghbdtn", Lang::En, Lang::Ru), "Привет");
            assert_eq!(c("руддщ", Lang::Ru, Lang::En), "hello");
            assert_eq!(c("vbh", Lang::En, Lang::Ru), "мир");
            assert_eq!(c(",", Lang::En, Lang::Ru), "б");
            assert_eq!(c("ntcn123", Lang::En, Lang::Ru), "тест123");
            assert_eq!(c("a€😀b", Lang::En, Lang::Ru), "ф€😀и");
        }
    }

    #[test]
    fn layouts_differ() {
        let (mac, pc) = (KeyMap::us_russian(), KeyMap::us_russian_pc());
        assert_eq!(mac.char_for(Lang::Ru, 42, false), Some('ё'));
        assert_eq!(pc.char_for(Lang::Ru, 10, false), Some('ё'));
        assert_eq!(mac.char_for(Lang::Ru, 22, true), Some(','));
        assert_eq!(pc.char_for(Lang::Ru, 22, true), Some(':'));
    }

    #[test]
    fn round_trip_all_mapped() {
        for (km, ru) in [
            (KeyMap::us_russian(), RU_MAC),
            (KeyMap::us_russian_pc(), RU_PC),
        ] {
            for (from, rows) in [(Lang::En, US), (Lang::Ru, ru)] {
                for &(_, lo, hi) in rows {
                    for ch in [lo, hi] {
                        let Some((k, s)) = km.key_for(from, ch) else {
                            panic!("{ch} unmapped")
                        };
                        let there = km.char_for(from.other(), k, s).unwrap();
                        // Chars sharing a key-pair with another char can't be inverted (e.g. Ru ',').
                        if km.key_for(from.other(), there) == Some((k, s)) {
                            let s_in = ch.to_string();
                            let out = km.convert(
                                &km.convert(&s_in, from, from.other()),
                                from.other(),
                                from,
                            );
                            assert_eq!(out, s_in);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn letters_round_trip_always() {
        let km = KeyMap::us_russian_pc();
        let ru = "йцукенгшщзхъфывапролджэячсмитьбюёЙЦУКЕНГШЩЗХЪФЫВАПРОЛДЖЭЯЧСМИТЬБЮЁ";
        assert_eq!(ru.chars().count(), 66);
        assert_eq!(
            km.convert(&km.convert(ru, Lang::Ru, Lang::En), Lang::En, Lang::Ru),
            ru
        );
    }
}
