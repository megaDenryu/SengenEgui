//! 開く際の最大化を OS が確認した記録。最小化を除く最初の解除で使い切り、利用者による後の最大化へ持ち越さない。

use crate::measure::縦横の論理画素;
use crate::panel_layout::ウインドウの番号;

#[derive(Clone, Copy, Default)]
pub(super) struct 最大化の確認 {
    小さい枠: Option<縦横の論理画素>,
}

impl 最大化の確認 {
    pub(super) fn from小さい枠(小さい枠: 縦横の論理画素) -> Self {
        Self {
            小さい枠: Some(小さい枠),
        }
    }

    pub(super) fn 記憶の識別子(
        部品: egui::Id, 番号: ウインドウの番号
    ) -> egui::Id {
        部品.with(("最大化の確認", 番号))
    }

    pub(super) fn take小さい枠(&mut self) -> Option<縦横の論理画素> {
        self.小さい枠.take()
    }
}
