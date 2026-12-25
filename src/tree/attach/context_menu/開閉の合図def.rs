//! @external egui は右クリックを、指している所の一番上の押せる部品1つにだけ渡す。子の反応だけを見ると、子との間に落とし先の枠や横並びの容器があるとき、子の中の右クリックが返らない。そのため、子の描いた矩形の中で右クリックされたかを見る。
//! @contract 矩形の中の判定は、上に別の層(浮いた画面・開いたメニュー・モーダル)が重なっている点を含まない。

/// @contract 右クリックメニューを1回の描画で開くか閉じるかの合図。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum メニューの開閉の合図 {
    開く(egui::Pos2),
    閉じる,
    そのまま,
}

impl メニューの開閉の合図 {
    /// @contract 右ボタンの長押しとドラッグは egui がクリックと数えないので開かない。画面を指で長く押した場合は、子を含む反応の長押しで開く。
    pub(super) fn 判定する(
        ui: &egui::Ui,
        反応: &egui::Response,
        内側が受けたか: bool,
    ) -> Self {
        let 右クリックされた位置 = ui
            .input(|入力| {
                入力
                    .pointer
                    .button_clicked(egui::PointerButton::Secondary)
                    .then(|| 入力.pointer.interact_pos())
                    .flatten()
            })
            .filter(|_| ui.is_enabled() && ui.rect_contains_pointer(反応.rect));
        let 長押しされた位置 = 反応
            .interact_pointer_pos()
            .filter(|_| 反応.long_touched());
        match 右クリックされた位置
            .or(長押しされた位置)
            .filter(|_| !内側が受けたか)
        {
            Some(位置) => Self::開く(位置),
            None if 反応.clicked() => Self::閉じる,
            None => Self::そのまま,
        }
    }

    pub(super) fn to開閉の命令(self) -> Option<egui::SetOpenCommand> {
        match self {
            Self::開く(_) => Some(egui::SetOpenCommand::Bool(true)),
            Self::閉じる => Some(egui::SetOpenCommand::Bool(false)),
            Self::そのまま => None,
        }
    }
}
