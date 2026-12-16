//! ボタンと選択ボタンの前のアイコンを描けなかった理由。ポインタが乗ったときに見せる文を持つ。

use std::fmt;

use crate::icon::アイコンの不正;

/// 前のアイコンの描画Errorとは、ボタンか選択ボタンの前のアイコンを描けなかった理由の区別のことである。
pub(super) enum 前のアイコンの描画Error {
    /// アイコンそのものを描けない。中身はアイコンを描けない理由である。
    アイコンを描けない(アイコンの不正),
    /// 文字も説明も無いボタンへ、アイコンだけを付けた。説明を持たない押せるアイコンになるため、描かない。
    説明の無いアイコンだけのボタン,
}

impl fmt::Display for 前のアイコンの描画Error {
    fn fmt(&self, 出力: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::アイコンを描けない(不正) => write!(出力, "{不正}"),
            Self::説明の無いアイコンだけのボタン => write!(
                出力,
                "文字も説明も無いボタンへアイコンだけを付けても組めない。アイコンだけのボタンは `アイコンのボタン` で、アイコンだけの選択ボタンは `アイコンの選択ボタン` で作る"
            ),
        }
    }
}

impl 前のアイコンの描画Error {
    /// 理由を、ポインタが乗ったときに出す。押せるときも押せないときも出す。
    pub(super) fn 反応へ付ける(&self, 反応: egui::Response) -> egui::Response {
        反応
            .on_hover_text(self.to_string())
            .on_disabled_hover_text(self.to_string())
    }
}
