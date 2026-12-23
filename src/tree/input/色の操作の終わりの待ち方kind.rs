/// @contract 画面が開いている間に、まだ知らせていない色の変化がいつ終わりになるかの区別。画面が閉じた描画は、この区別によらず終わりである。
#[derive(Clone, Copy)]
pub(super) enum 色の操作の終わりの待ち方Kind {
    ポインタを放すまで,
    焦点が離れるまで {
        変えた時の持ち主: Option<egui::Id>,
    },
}

impl 色の操作の終わりの待ち方Kind {
    pub(super) fn from今の描画(eguiの本体: &egui::Context) -> Self {
        let ポインタで変えたか = eguiの本体
            .input(|入力| 入力.pointer.any_down() || 入力.pointer.any_released());
        if ポインタで変えたか {
            Self::ポインタを放すまで
        } else {
            Self::焦点が離れるまで {
                変えた時の持ち主: eguiの本体.memory(|記憶域| 記憶域.focused()),
            }
        }
    }

    pub(super) fn 終わったか(self, eguiの本体: &egui::Context) -> bool {
        if eguiの本体.input(|入力| 入力.pointer.any_down()) {
            return false;
        }
        match self {
            Self::ポインタを放すまで => true,
            Self::焦点が離れるまで {
                変えた時の持ち主
            } => {
                let 今の持ち主 = eguiの本体.memory(|記憶域| 記憶域.focused());
                今の持ち主.is_none() || 今の持ち主 != 変えた時の持ち主
            }
        }
    }
}
