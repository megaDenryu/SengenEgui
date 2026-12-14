//! 文字の折り返し方。文字が置ける幅に入りきらないときの扱いの区別である。

/// 文字の折り返し方Kindとは、文字が置ける幅に入りきらないときに、折り返すか・末尾を省くか・折り返さないかの選び方のことである。
/// 選択肢は 語の切れ目で折り返す・折り返さず末尾を省く・折り返さない であり、egui の `TextWrapMode` の `Wrap`・`Truncate`・`Extend` に当たる。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum 文字の折り返し方Kind {
    /// 置ける幅に入りきらない文字を、語の切れ目で次の行へ折り返す。
    語の切れ目で折り返す,
    /// 折り返さず、置ける幅に入りきらない末尾を省略記号に替えて1行に収める。
    折り返さず末尾を省く,
    /// 折り返さず、文字の幅のぶん置ける幅を超えて広がる。
    折り返さない,
}

impl 文字の折り返し方Kind {
    // egui の折り返し方から作る。egui から受け取る境界でだけ使う。
    pub(crate) fn eguiの折り返し方から作る(折り返し方: egui::TextWrapMode) -> Self {
        match 折り返し方 {
            egui::TextWrapMode::Wrap => Self::語の切れ目で折り返す,
            egui::TextWrapMode::Truncate => Self::折り返さず末尾を省く,
            egui::TextWrapMode::Extend => Self::折り返さない,
        }
    }

    // egui の折り返し方へ写す。egui へ渡す境界でだけ使う。
    pub(crate) fn to_egui(self) -> egui::TextWrapMode {
        match self {
            Self::語の切れ目で折り返す => egui::TextWrapMode::Wrap,
            Self::折り返さず末尾を省く => egui::TextWrapMode::Truncate,
            Self::折り返さない => egui::TextWrapMode::Extend,
        }
    }
}
