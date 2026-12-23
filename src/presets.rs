#![allow(dead_code)]
pub mod horizontal {
    use crate::Set;
    /// `+---+---+`
    pub const ASCII: Set = Set {
        start: '+',
        rep_1: '-',
        center: '+',
        rep_2: '-',
        end: '+',
        left_center: None,
        right_center: None,
    };
    /// `⠺⠿⠿⠿⠿⠿⠿⠿⠗`
    pub const BRAILLE_3_POINTED_FILLED: Set = Set {
        start: '⠺',
        rep_1: '⠿',
        center: '⠿',
        rep_2: '⠿',
        end: '⠗',
        left_center: None,
        right_center: None,
    };
    /// `⠪⠭⠭⠭⠭⠭⠭⠭⠕`
    pub const BRAILLE_3_POINTED_HOLLOW: Set = Set {
        start: '⠪',
        rep_1: '⠭',
        center: '⠭',
        rep_2: '⠭',
        end: '⠕',
        left_center: None,
        right_center: None,
    };
    /// `⠮⠭⠭⠭⠭⠭⠭⠭⠵`
    pub const BRAILLE_3_UP_HOLLOW: Set = Set {
        start: '⠮',
        rep_1: '⠭',
        center: '⠭',
        rep_2: '⠭',
        end: '⠵',
        left_center: None,
        right_center: None,
    };
    /// `⠾⠿⠿⠿⠿⠿⠿⠿⠷`
    pub const BRAILLE_3_UP_FILLED: Set = Set {
        start: '⠾',
        rep_1: '⠿',
        center: '⠿',
        rep_2: '⠿',
        end: '⠷',
        left_center: None,
        right_center: None,
    };
    /// `⠻⠿⠿⠿⠿⠿⠿⠿⠟`
    pub const BRAILLE_3_DOWN_FILLED: Set = Set {
        start: '⠻',
        rep_1: '⠿',
        center: '⠿',
        rep_2: '⠿',
        end: '⠟',
        left_center: None,
        right_center: None,
    };
    /// `⠫⠭⠭⠭⠭⠭⠭⠭⠝`
    pub const BRAILLE_3_DOWN_HOLLOW: Set = Set {
        start: '⠫',
        rep_1: '⠭',
        center: '⠭',
        rep_2: '⠭',
        end: '⠝',
        left_center: None,
        right_center: None,
    };
    /// `⠻⠿⠿⠿⠿⠿⠿⠿⠷`
    pub const BRAILLE_3_PARALLELOGRAM_LEFT_FILLED:
        Set = Set {
        start: '⠻',
        rep_1: '⠿',
        center: '⠿',
        rep_2: '⠿',
        end: '⠷',
        left_center: None,
        right_center: None,
    };
    /// `⠫⠭⠭⠭⠭⠭⠭⠭⠵`
    pub const BRAILLE_3_PARALLELOGRAM_LEFT_HOLLOW:
        Set = Set {
        start: '⠫',
        rep_1: '⠭',
        center: '⠭',
        rep_2: '⠭',
        end: '⠵',
        left_center: None,
        right_center: None,
    };
    /// `⠾⠿⠿⠿⠿⠿⠿⠿⠟`
    pub const BRAILLE_3_PARALLELOGRAM_RIGHT_FILLED:
        Set = Set {
        start: '⠾',
        rep_1: '⠿',
        center: '⠿',
        rep_2: '⠿',
        end: '⠟',
        left_center: None,
        right_center: None,
    };
    /// `⠮⠭⠭⠭⠭⠭⠭⠭⠝`
    pub const BRAILLE_3_PARALLELOGRAM_RIGHT_HOLLOW:
        Set = Set {
        start: '⠮',
        rep_1: '⠭',
        center: '⠭',
        rep_2: '⠭',
        end: '⠝',
        left_center: None,
        right_center: None,
    };
}
pub mod vertical {
    use crate::Set;
    pub const ASCII: Set = Set {
        start: '+',
        rep_1: '|',
        center: '+',
        rep_2: '|',
        end: '+',
        left_center: None,
        right_center: None,
    };
}
pub mod borders {
    pub mod plain {
        use crate::Set;

        /// ┐\
        /// │\
        /// │\
        /// │\
        /// │\
        /// │\
        /// ┘
        pub const RIGHT: Set = Set {
            start: '┐',
            rep_1: '│',
            center: '│',
            rep_2: '│',
            end: '┘',
            left_center: None,
            right_center: None,
        };

        /// ┌\
        /// │\
        /// │\
        /// │\
        /// │\
        /// │\
        /// └
        pub const LEFT: Set = Set {
            start: '┌',
            rep_1: '│',
            center: '│',
            rep_2: '│',
            end: '└',
            left_center: None,
            right_center: None,
        };

        /// ┌───────┐
        pub const TOP: Set = Set {
            start: '┌',
            rep_1: '─',
            center: '─',
            rep_2: '─',
            end: '┐',
            left_center: None,
            right_center: None,
        };

        /// └───────┘
        pub const BOTTOM: Set = Set {
            start: '└',
            rep_1: '─',
            center: '─',
            rep_2: '─',
            end: '┘',
            left_center: None,
            right_center: None,
        };

        /// ┬\
        /// │\
        /// │\
        /// │\
        /// │\
        /// │\
        /// ┴
        pub const SPLIT_VERT_STRAIGHT: Set = Set {
            start: '┬',
            rep_1: '│',
            center: '│',
            rep_2: '│',
            end: '┴',
            left_center: None,
            right_center: None,
        };

        /// ┬\
        /// │\
        /// │\
        /// ┼\
        /// │\
        /// │\
        /// ┴
        pub const SPLIT_VERT_CROSS: Set = Set {
            start: '┬',
            rep_1: '│',
            center: '┼',
            rep_2: '│',
            end: '┴',
            left_center: None,
            right_center: None,
        };

        /// ┬\
        /// │\
        /// │\
        /// │\
        /// │\
        /// │\
        /// ┼
        pub const SPLIT_VERT_STRAIGHT_CROSS_BOTTOM:
            Set = Set {
            start: '┬',
            rep_1: '│',
            center: '│',
            rep_2: '│',
            end: '┼',
            left_center: None,
            right_center: None,
        };

        /// ┼\
        /// │\
        /// │\
        /// ┼\
        /// │\
        /// │\
        /// ┼
        pub const SPLIT_VERT_CROSS_CROSS: Set = Set {
            start: '┼',
            rep_1: '│',
            center: '┼',
            rep_2: '│',
            end: '┼',
            left_center: None,
            right_center: None,
        };

        /// ┼\
        /// │\
        /// │\
        /// │\
        /// │\
        /// │\
        /// ┼
        pub const SPLIT_VERT_STRAIGHT_CROSS: Set =
            Set {
                start: '┼',
                rep_1: '│',
                center: '│',
                rep_2: '│',
                end: '┼',
                left_center: None,
                right_center: None,
            };

        /// ┼\
        /// │\
        /// │\
        /// │\
        /// │\
        /// │\
        /// ┴
        pub const SPLIT_VERT_STRAIGHT_CROSS_TOP: Set =
            Set {
                start: '┼',
                rep_1: '│',
                center: '│',
                rep_2: '│',
                end: '┴',
                left_center: None,
                right_center: None,
            };

        /// ├───┼───┤
        pub const SPLIT_HOR_CROSS: Set = Set {
            start: '├',
            rep_1: '─',
            center: '┼',
            rep_2: '─',
            end: '┤',
            left_center: None,
            right_center: None,
        };

        /// ├───────┤
        pub const SPLIT_HOR_STRAIGHT: Set = Set {
            start: '├',
            rep_1: '─',
            center: '─',
            rep_2: '─',
            end: '┤',
            left_center: None,
            right_center: None,
        };

        /// ┼───────┼
        pub const SPLIT_HOR_STRAIGHT_CROSS: Set =
            Set {
                start: '┼',
                rep_1: '─',
                center: '─',
                rep_2: '─',
                end: '┼',
                left_center: None,
                right_center: None,
            };

        /// ┼───┼───┼
        pub const SPLIT_HOR_CROSS_CROSS: Set = Set {
            start: '┼',
            rep_1: '─',
            center: '┼',
            rep_2: '─',
            end: '┼',
            left_center: None,
            right_center: None,
        };

        /// ├───────┼
        pub const SPLIT_HOR_STRAIGHT_CROSS_RIGHT: Set =
            Set {
                start: '├',
                rep_1: '─',
                center: '─',
                rep_2: '─',
                end: '┼',
                left_center: None,
                right_center: None,
            };

        /// ┼───────┤
        pub const SPLIT_HOR_STRAIGHT_CROSS_LEFT: Set =
            Set {
                start: '┼',
                rep_1: '─',
                center: '─',
                rep_2: '─',
                end: '┤',
                left_center: None,
                right_center: None,
            };
    }
    pub mod double {
        use crate::Set;

        /// ╗\
        /// ║\
        /// ║\
        /// ║\
        /// ║\
        /// ║\
        /// ╝
        pub const RIGHT: Set = Set {
            start: '╗',
            rep_1: '║',
            center: '║',
            rep_2: '║',
            end: '╝',
            left_center: None,
            right_center: None,
        };

        /// ╔\
        /// ║\
        /// ║\
        /// ║\
        /// ║\
        /// ║\
        /// ╚
        pub const LEFT: Set = Set {
            start: '╔',
            rep_1: '║',
            center: '║',
            rep_2: '║',
            end: '╚',
            left_center: None,
            right_center: None,
        };

        /// ╔═══════╗
        pub const TOP: Set = Set {
            start: '╔',
            rep_1: '═',
            center: '═',
            rep_2: '═',
            end: '╗',
            left_center: None,
            right_center: None,
        };

        /// ╚═══════╝
        pub const BOTTOM: Set = Set {
            start: '╚',
            rep_1: '═',
            center: '═',
            rep_2: '═',
            end: '╝',
            left_center: None,
            right_center: None,
        };

        /// ╦\
        /// ║\
        /// ║\
        /// ║\
        /// ║\
        /// ║\
        /// ╩
        pub const SPLIT_VERT_STRAIGHT: Set = Set {
            start: '╦',
            rep_1: '║',
            center: '║',
            rep_2: '║',
            end: '╩',
            left_center: None,
            right_center: None,
        };

        /// ╦\
        /// ║\
        /// ║\
        /// ╬\
        /// ║\
        /// ║\
        /// ╩
        pub const SPLIT_VERT_CROSS: Set = Set {
            start: '╦',
            rep_1: '║',
            center: '╬',
            rep_2: '║',
            end: '╩',
            left_center: None,
            right_center: None,
        };

        /// ╦\
        /// ║\
        /// ║\
        /// ║\
        /// ║\
        /// ║\
        /// ╬
        pub const SPLIT_VERT_STRAIGHT_CROSS_BOTTOM:
            Set = Set {
            start: '╦',
            rep_1: '║',
            center: '║',
            rep_2: '║',
            end: '╬',
            left_center: None,
            right_center: None,
        };

        /// ╬\
        /// ║\
        /// ║\
        /// ╬\
        /// ║\
        /// ║\
        /// ╬
        pub const SPLIT_VERT_CROSS_CROSS: Set = Set {
            start: '╬',
            rep_1: '║',
            center: '╬',
            rep_2: '║',
            end: '╬',
            left_center: None,
            right_center: None,
        };

        /// ╬\
        /// ║\
        /// ║\
        /// ║\
        /// ║\
        /// ║\
        /// ╬
        pub const SPLIT_VERT_STRAIGHT_CROSS: Set =
            Set {
                start: '╬',
                rep_1: '║',
                center: '║',
                rep_2: '║',
                end: '╬',
                left_center: None,
                right_center: None,
            };

        /// ╬\
        /// ║\
        /// ║\
        /// ║\
        /// ║\
        /// ║\
        /// ╩
        pub const SPLIT_VERT_STRAIGHT_CROSS_TOP: Set =
            Set {
                start: '╬',
                rep_1: '║',
                center: '║',
                rep_2: '║',
                end: '╩',
                left_center: None,
                right_center: None,
            };
    }
    pub mod rounded {
        use crate::Set;

        /// ╮\
        /// │\
        /// │\
        /// │\
        /// │\
        /// │\
        /// ╯
        pub const RIGHT: Set = Set {
            start: '╮',
            rep_1: '│',
            center: '│',
            rep_2: '│',
            end: '╯',
            left_center: None,
            right_center: None,
        };

        /// ╭\
        /// │\
        /// │\
        /// │\
        /// │\
        /// │\
        /// ╰
        pub const LEFT: Set = Set {
            start: '╭',
            rep_1: '│',
            center: '│',
            rep_2: '│',
            end: '╰',
            left_center: None,
            right_center: None,
        };

        /// ╭───────╮
        pub const TOP: Set = Set {
            start: '╭',
            rep_1: '─',
            center: '─',
            rep_2: '─',
            end: '╮',
            left_center: None,
            right_center: None,
        };

        /// ╰───────╯
        pub const BOTTOM: Set = Set {
            start: '╰',
            rep_1: '─',
            center: '─',
            rep_2: '─',
            end: '╯',
            left_center: None,
            right_center: None,
        };

        /// ╭\
        /// │\
        /// │\
        /// │\
        /// │\
        /// │\
        /// ╰
        pub const SPLIT_VERT_STRAIGHT: Set = Set {
            start: '╭',
            rep_1: '│',
            center: '│',
            rep_2: '│',
            end: '╰',
            left_center: None,
            right_center: None,
        };

        /// ╭\
        /// │\
        /// │\
        /// ┼\
        /// │\
        /// │\
        /// ╰
        pub const SPLIT_VERT_CROSS: Set = Set {
            start: '╭',
            rep_1: '│',
            center: '┼',
            rep_2: '│',
            end: '╰',
            left_center: None,
            right_center: None,
        };

        /// ╭\
        /// │\
        /// │\
        /// │\
        /// │\
        /// │\
        /// ┼
        pub const SPLIT_VERT_STRAIGHT_CROSS_BOTTOM:
            Set = Set {
            start: '╭',
            rep_1: '│',
            center: '│',
            rep_2: '│',
            end: '┼',
            left_center: None,
            right_center: None,
        };

        /// ┼\
        /// │\
        /// │\
        /// ┼\
        /// │\
        /// │\
        /// ┼
        pub const SPLIT_VERT_CROSS_CROSS: Set = Set {
            start: '┼',
            rep_1: '│',
            center: '┼',
            rep_2: '│',
            end: '┼',
            left_center: None,
            right_center: None,
        };

        /// ┼\
        /// │\
        /// │\
        /// │\
        /// │\
        /// │\
        /// ┼
        pub const SPLIT_VERT_STRAIGHT_CROSS: Set =
            Set {
                start: '┼',
                rep_1: '│',
                center: '│',
                rep_2: '│',
                end: '┼',
                left_center: None,
                right_center: None,
            };

        /// ┼\
        /// │\
        /// │\
        /// │\
        /// │\
        /// │\
        /// ╰
        pub const SPLIT_VERT_STRAIGHT_CROSS_TOP: Set =
            Set {
                start: '┼',
                rep_1: '│',
                center: '│',
                rep_2: '│',
                end: '╰',
                left_center: None,
                right_center: None,
            };

        /// ╭───┼───╮
        pub const SPLIT_HOR_CROSS: Set = Set {
            start: '╭',
            rep_1: '─',
            center: '┼',
            rep_2: '─',
            end: '╮',
            left_center: None,
            right_center: None,
        };

        /// ╭───────╮
        pub const SPLIT_HOR_STRAIGHT: Set = Set {
            start: '╭',
            rep_1: '─',
            center: '─',
            rep_2: '─',
            end: '╮',
            left_center: None,
            right_center: None,
        };

        /// ┼───────┼
        pub const SPLIT_HOR_STRAIGHT_CROSS: Set =
            Set {
                start: '┼',
                rep_1: '─',
                center: '─',
                rep_2: '─',
                end: '┼',
                left_center: None,
                right_center: None,
            };

        /// ┼───┼───┼
        pub const SPLIT_HOR_CROSS_CROSS: Set = Set {
            start: '┼',
            rep_1: '─',
            center: '┼',
            rep_2: '─',
            end: '┼',
            left_center: None,
            right_center: None,
        };

        /// ╭───────┼
        pub const SPLIT_HOR_STRAIGHT_CROSS_RIGHT: Set =
            Set {
                start: '╭',
                rep_1: '─',
                center: '─',
                rep_2: '─',
                end: '┼',
                left_center: None,
                right_center: None,
            };

        /// ┼───────╮
        pub const SPLIT_HOR_STRAIGHT_CROSS_LEFT: Set =
            Set {
                start: '┼',
                rep_1: '─',
                center: '─',
                rep_2: '─',
                end: '╮',
                left_center: None,
                right_center: None,
            };
    }
    pub mod thick {
        use crate::Set;

        /// ┓\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ┛
        pub const RIGHT: Set = Set {
            start: '┓',
            rep_1: '┃',
            center: '┃',
            rep_2: '┃',
            end: '┛',
            left_center: None,
            right_center: None,
        };

        /// ┏\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ┗
        pub const LEFT: Set = Set {
            start: '┏',
            rep_1: '┃',
            center: '┃',
            rep_2: '┃',
            end: '┗',
            left_center: None,
            right_center: None,
        };

        /// ┏━━━━━━━┓
        pub const TOP: Set = Set {
            start: '┏',
            rep_1: '━',
            center: '━',
            rep_2: '━',
            end: '┓',
            left_center: None,
            right_center: None,
        };

        /// ┗━━━━━━━┛
        pub const BOTTOM: Set = Set {
            start: '┗',
            rep_1: '━',
            center: '━',
            rep_2: '━',
            end: '┛',
            left_center: None,
            right_center: None,
        };

        /// ┳\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ┻
        pub const SPLIT_VERT_STRAIGHT: Set = Set {
            start: '┳',
            rep_1: '┃',
            center: '┃',
            rep_2: '┃',
            end: '┻',
            left_center: None,
            right_center: None,
        };

        /// ┳\
        /// ┃\
        /// ┃\
        /// ╋\
        /// ┃\
        /// ┃\
        /// ┻
        pub const SPLIT_VERT_CROSS: Set = Set {
            start: '┳',
            rep_1: '┃',
            center: '╋',
            rep_2: '┃',
            end: '┻',
            left_center: None,
            right_center: None,
        };

        /// ┳\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ╋
        pub const SPLIT_VERT_STRAIGHT_CROSS_BOTTOM:
            Set = Set {
            start: '┳',
            rep_1: '┃',
            center: '┃',
            rep_2: '┃',
            end: '╋',
            left_center: None,
            right_center: None,
        };

        /// ╋\
        /// ┃\
        /// ┃\
        /// ╋\
        /// ┃\
        /// ┃\
        /// ╋
        pub const SPLIT_VERT_CROSS_CROSS: Set = Set {
            start: '╋',
            rep_1: '┃',
            center: '╋',
            rep_2: '┃',
            end: '╋',
            left_center: None,
            right_center: None,
        };

        /// ╋\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ╋
        pub const SPLIT_VERT_STRAIGHT_CROSS: Set =
            Set {
                start: '╋',
                rep_1: '┃',
                center: '┃',
                rep_2: '┃',
                end: '╋',
                left_center: None,
                right_center: None,
            };

        /// ╋\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ┃\
        /// ┻
        pub const SPLIT_VERT_STRAIGHT_CROSS_TOP: Set =
            Set {
                start: '╋',
                rep_1: '┃',
                center: '┃',
                rep_2: '┃',
                end: '┻',
                left_center: None,
                right_center: None,
            };

        /// ┣━━━╋━━━┫
        pub const SPLIT_HOR_CROSS: Set = Set {
            start: '┣',
            rep_1: '━',
            center: '╋',
            rep_2: '━',
            end: '┫',
            left_center: None,
            right_center: None,
        };

        /// ┣━━━━━━━┫
        pub const SPLIT_HOR_STRAIGHT: Set = Set {
            start: '┣',
            rep_1: '━',
            center: '━',
            rep_2: '━',
            end: '┫',
            left_center: None,
            right_center: None,
        };

        /// ╋━━━━━━━╋
        pub const SPLIT_HOR_STRAIGHT_CROSS: Set =
            Set {
                start: '╋',
                rep_1: '━',
                center: '━',
                rep_2: '━',
                end: '╋',
                left_center: None,
                right_center: None,
            };

        /// ╋━━━╋━━━╋
        pub const SPLIT_HOR_CROSS_CROSS: Set = Set {
            start: '╋',
            rep_1: '━',
            center: '╋',
            rep_2: '━',
            end: '╋',
            left_center: None,
            right_center: None,
        };

        /// ┣━━━━━━━╋
        pub const SPLIT_HOR_STRAIGHT_CROSS_RIGHT: Set =
            Set {
                start: '┣',
                rep_1: '━',
                center: '━',
                rep_2: '━',
                end: '╋',
                left_center: None,
                right_center: None,
            };

        /// ╋━━━━━━━┫
        pub const SPLIT_HOR_STRAIGHT_CROSS_LEFT: Set =
            Set {
                start: '╋',
                rep_1: '━',
                center: '━',
                rep_2: '━',
                end: '┫',
                left_center: None,
                right_center: None,
            };
    }
}
pub mod neutral {
    pub const EMPTY: crate::Set = crate::Set {
        start: ' ',
        rep_1: ' ',
        center: ' ',
        rep_2: ' ',
        end: ' ',
        left_center: None,
        right_center: None,
    };
}
pub mod test_sets {
    use crate::Set;
    pub const VERTICAL: Set = Set {
        start: '+',
        rep_1: '│',
        center: '+',
        rep_2: '│',
        end: '+',
        left_center: None,
        right_center: None,
    };
    pub const HORIZONTAL: Set = Set {
        start: '+',
        rep_1: '─',
        center: '+',
        rep_2: '─',
        end: '+',
        left_center: None,
        right_center: None,
    };
}
