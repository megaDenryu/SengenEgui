//! @purpose 選択欄の、閉じた欄の幅の決め方。幅を固定したときの、長い文字の縮め方と全体の見せ方もここに閉じる。

use crate::measure::論理画素;

/// 選択欄の幅の指定とは、閉じた欄の幅の決め方のことである。
/// 固定したときは、欄の幅が現在の文字の長さで変わらない。収まらない文字は末尾を「…」に縮め、閉じている間にポインタを乗せると全体を説明に出す。
#[derive(Clone, Copy)]
pub(super) enum 選択欄の幅の指定 {
    /// 欄の幅の下限は、egui の既定の幅である。
    指定しない,
    /// 欄の幅は、指定した幅を下限にし、長い文字は欄を広げる。
    最小(論理画素),
    /// 欄の幅は、現在の文字によらず指定した幅になる。
    固定(論理画素),
}

impl 選択欄の幅の指定 {
    /// 指定した幅。指定しないときは None である。
    pub(super) fn 指定した幅(self) -> Option<論理画素> {
        match self {
            Self::指定しない => None,
            Self::最小(幅) | Self::固定(幅) => Some(幅),
        }
    }

    /// egui の欄へ、指定した幅と、固定のときの末尾の省き方を当てる。
    pub(super) fn 欄へ当てる(self, 欄: egui::ComboBox) -> egui::ComboBox {
        let 幅を当てた欄 = match self.指定した幅() {
            Some(幅) => 欄.width(幅.eguiへ渡す値()),
            None => 欄,
        };
        match self {
            Self::固定(_) => 幅を当てた欄.truncate(),
            Self::指定しない | Self::最小(_) => 幅を当てた欄,
        }
    }

    /// 欄を描く `ui` の幅を、固定のとき指定した幅までに限って、中身を描く。
    /// egui は、末尾を省く文字を、描く `ui` の残りの幅に合わせて縮めるためである。
    pub(super) fn 幅を限って描く<R>(
        self,
        ui: &mut egui::Ui,
        中身: impl FnOnce(&mut egui::Ui) -> R,
    ) -> R {
        match self {
            Self::固定(幅) => {
                ui.scope(|内側| {
                    内側.set_max_width(幅.eguiへ渡す値());
                    中身(内側)
                })
                .inner
            }
            Self::指定しない | Self::最小(_) => 中身(ui),
        }
    }

    /// 閉じている欄の反応へ、固定のとき、現在の文字の全体を説明として付ける。文字が空なら付けない。
    pub(super) fn 閉じた欄の全体を説明で補う(
        self,
        反応: egui::Response,
        現在の文字: &str,
    ) -> egui::Response {
        match self {
            Self::固定(_) if !現在の文字.is_empty() => 反応.on_hover_text(現在の文字),
            Self::固定(_) | Self::指定しない | Self::最小(_) => 反応,
        }
    }
}
