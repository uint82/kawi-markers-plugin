use kawi_plugin_sdk::types::DecorationStyle;

// Variant order is severity: a line sign keeps the highest variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Note,
    Test,
    Perf,
    Todo,
    Warn,
    Hack,
    Fix,
}

struct KindSpec {
    keywords: &'static [&'static str],
    group: &'static str,
    colon_group: &'static str,
    text_group: &'static str,
    sign: &'static str,
    style: DecorationStyle,
}

const KIND_SPECS: [KindSpec; 7] = [
    KindSpec {
        keywords: &["NOTE", "INFO"],
        group: "note",
        colon_group: "note_colon",
        text_group: "note_text",
        sign: "N",
        style: DecorationStyle::Success,
    },
    KindSpec {
        keywords: &["TEST", "TESTING", "PASSED", "FAILED"],
        group: "test",
        colon_group: "test_colon",
        text_group: "test_text",
        sign: "X",
        style: DecorationStyle::Accent,
    },
    KindSpec {
        keywords: &["PERF", "OPTIM", "PERFORMANCE", "OPTIMIZE"],
        group: "perf",
        colon_group: "perf_colon",
        text_group: "perf_text",
        sign: "P",
        style: DecorationStyle::Accent,
    },
    KindSpec {
        keywords: &["TODO"],
        group: "todo",
        colon_group: "todo_colon",
        text_group: "todo_text",
        sign: "T",
        style: DecorationStyle::Info,
    },
    KindSpec {
        keywords: &["WARN", "WARNING", "XXX"],
        group: "warn",
        colon_group: "warn_colon",
        text_group: "warn_text",
        sign: "W",
        style: DecorationStyle::Warning,
    },
    KindSpec {
        keywords: &["HACK"],
        group: "hack",
        colon_group: "hack_colon",
        text_group: "hack_text",
        sign: "H",
        style: DecorationStyle::Warning,
    },
    KindSpec {
        keywords: &["FIX", "FIXME", "BUG", "FIXIT", "ISSUE"],
        group: "fix",
        colon_group: "fix_colon",
        text_group: "fix_text",
        sign: "!",
        style: DecorationStyle::Error,
    },
];

impl Kind {
    pub const ALL: [Self; 7] = [
        Self::Fix,
        Self::Todo,
        Self::Hack,
        Self::Warn,
        Self::Perf,
        Self::Note,
        Self::Test,
    ];

    fn spec(self) -> &'static KindSpec {
        &KIND_SPECS[self as usize]
    }

    pub fn label(self) -> &'static str {
        self.spec().keywords[0]
    }

    pub fn keywords(self) -> &'static [&'static str] {
        self.spec().keywords
    }

    pub fn group(self) -> &'static str {
        self.spec().group
    }

    pub fn colon_group(self) -> &'static str {
        self.spec().colon_group
    }

    pub fn text_group(self) -> &'static str {
        self.spec().text_group
    }

    pub fn sign(self) -> &'static str {
        self.spec().sign
    }

    pub fn style(self) -> DecorationStyle {
        self.spec().style
    }
}
