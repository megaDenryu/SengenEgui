//! 文字の折り返し方。文字が置ける幅に入りきらないときの扱いの区別である。

/// 文字の折り返し方Kindとは、文字が置ける幅に入りきらないときに、折り返すか・末尾を省くか・折り返さないかの選び方のことである。
/// 選択肢は 外のUiの折り返し方に従う・語の切れ目で折り返す・折り返さず末尾を省く・折り返さない である。
/// 後の3つは egui の `TextWrapMode` の `Wrap`・`Truncate`・`Extend` に当たり、最初の1つは、文字を置く Ui の折り返し方をそのまま使う。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum 文字の折り返し方Kind {
    /// 文字を置く Ui の折り返し方に従う。縦の並びと折り返す横並びでは語の切れ目で折り返し、折り返さない横並びでは折り返さない。
    外のUiの折り返し方に従う,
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

    // egui の折り返し方へ写す。egui へ渡す境界でだけ使う。外のUiの折り返し方に従う選択肢は egui へ指定を渡さないので None を返す。
    pub(crate) fn to_egui(self) -> Option<egui::TextWrapMode> {
        match self {
            Self::外のUiの折り返し方に従う => None,
            Self::語の切れ目で折り返す => Some(egui::TextWrapMode::Wrap),
            Self::折り返さず末尾を省く => Some(egui::TextWrapMode::Truncate),
            Self::折り返さない => Some(egui::TextWrapMode::Extend),
        }
    }
}
