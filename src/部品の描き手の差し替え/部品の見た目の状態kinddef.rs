//! 部品の見た目の状態Kind。範囲を限って部品の見た目を固定するときに、どの状態の見た目へ固定するかを選ぶ値である。

/// 部品の見た目の状態Kindとは、`部品の見た目を固定する` が範囲の中の部品へ固定する、部品の状態の種類のことである。
/// 固定した状態は、ポインタとキーボードのフォーカスの本物の状態へ足され（論理和）、本物の状態を打ち消さない。
/// 選ばれている状態と使えない状態は、部品の既存の指定（選ばれている指定・`有効(false)`）で作れるため、ここには含めない。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum 部品の見た目の状態Kind {
    /// ポインタが乗っている状態。乗っているだけが真になる。
    ポインタが乗っている,
    /// ポインタのボタンを押している状態。egui は押している間を乗っているとも扱うため、乗っているも真になる。
    押している,
    /// キーボードのフォーカスがあり、入力中の状態。入力中だけが真になる。
    入力中,
}

impl 部品の見た目の状態Kind {
    /// 固定した状態が、部品の状態の「乗っているか」を真にするか。
    pub(crate) const fn 乗っているを真にするか(self) -> bool {
        matches!(self, Self::ポインタが乗っている | Self::押している)
    }

    /// 固定した状態が、部品の状態の「押しているか」を真にするか。
    pub(crate) const fn 押しているを真にするか(self) -> bool {
        matches!(self, Self::押している)
    }

    /// 固定した状態が、部品の状態の「入力中か」を真にするか。
    pub(crate) const fn 入力中を真にするか(self) -> bool {
        matches!(self, Self::入力中)
    }

    /// egui が部品の状態から見た目を選ぶ表（`widgets`）を、固定した状態の見た目へ入れ替える。
    /// egui は見た目を本物の反応（`Response`）から選び、反応は作れないため、本物の状態が何であっても固定した状態の見た目になるよう、
    /// 触っていない・乗っている・押している・入力中のそれぞれが引く行を、固定した状態の行へ揃える。
    /// 範囲選択の地と文字カーソルは、egui が反応でなく別の記憶から描くため、固定しない。
    pub(crate) fn apply見た目の表の入れ替え(self, 見た目: &mut egui::Visuals) {
        let 表 = &mut 見た目.widgets;
        match self {
            Self::ポインタが乗っている => {
                表.inactive = 表.hovered;
            }
            Self::押している | Self::入力中 => {
                表.inactive = 表.active;
                表.hovered = 表.active;
            }
        }
    }

    /// 入力中の文字入力の枠の線を、フォーカスがあるときの線（`selection.stroke`）へ揃える。
    /// egui の文字入力は、フォーカスがあるときだけ枠の線に `selection.stroke` を使い、ほかは状態ごとの `bg_stroke` を使う。
    /// 文字入力のほかの部品は、フォーカスがあっても状態の行の `bg_stroke` で描くため、この入れ替えは文字入力だけに当てる。
    /// 入力中でない固定では何もしない。
    pub(crate) fn apply文字入力の枠の線(self, 見た目: &mut egui::Visuals) {
        if !self.入力中を真にするか() {
            return;
        }
        let 線 = 見た目.selection.stroke;
        見た目.widgets.inactive.bg_stroke = 線;
        見た目.widgets.hovered.bg_stroke = 線;
        見た目.widgets.active.bg_stroke = 線;
    }
}
