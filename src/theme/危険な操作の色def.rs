//! 危険な操作の文字の色。テーマが決めた色を egui の一時記憶へ置き、`危険な操作の色で描く` を指定したボタンが描くときに読む。
//! 触っていないときはこの色で、乗ったときと押したときは、テーマの文字の色と同じ割合で目立たせる極(濃色では白、淡色では黒)へ寄せる。
//! 寄せるのは、面も枠も持たないボタン(`枠なし`。メニューの行)では、文字の色の変化が乗ったことを示すただ1つの反応のためである。

use super::mix::二色を混ぜる;
use super::palette::{マウスを乗せた文字へ寄せる割合, 押した文字へ寄せる割合};
use egui::Color32;

/// 危険な操作の色とは、テーマが決めた、危険な操作のボタンの文字の色のことである。None なら egui の見た目の失敗の色を使う。
#[derive(Clone, Copy, Default)]
pub(crate) struct 危険な操作の色 {
    pub(super) 色: Option<Color32>,
}

impl 危険な操作の色 {
    fn 識別子() -> egui::Id {
        egui::Id::new("sengen_egui_危険な操作の色")
    }

    /// egui の一時記憶へ置く。テーマの適用から呼ぶ。
    pub(super) fn 一時記憶へ置く(self, eguiの本体: &egui::Context) {
        eguiの本体.data_mut(|記憶域| 記憶域.insert_temp(Self::識別子(), self));
    }

    /// egui の一時記憶から読む。テーマを適用していなければ、色が None の値を返す。
    pub(crate) fn 一時記憶から読む(ui: &egui::Ui) -> Self {
        ui.data(|記憶域| 記憶域.get_temp::<Self>(Self::識別子()))
            .unwrap_or_default()
    }

    /// 見た目の、押せる部品の状態ごとの文字の色を、この色から導いた色にする。押せない部品の状態(`noninteractive`)は変えない。
    pub(crate) fn 文字の色へ当てる(self, 見た目: &mut egui::Visuals) {
        let 色 = self.色.unwrap_or(見た目.error_fg_color);
        let 極 = if 見た目.dark_mode {
            Color32::WHITE
        } else {
            Color32::BLACK
        };
        見た目.widgets.inactive.fg_stroke.color = 色;
        見た目.widgets.hovered.fg_stroke.color =
            二色を混ぜる(色, 極, マウスを乗せた文字へ寄せる割合);
        見た目.widgets.active.fg_stroke.color =
            二色を混ぜる(色, 極, 押した文字へ寄せる割合);
    }
}
